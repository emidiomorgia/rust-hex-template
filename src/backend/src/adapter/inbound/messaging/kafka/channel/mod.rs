//! Consumo di un topic con conferma manuale degli offset.
//!
//! L'offset di un messaggio si registra solo dopo la gestione, o dopo la scrittura confermata in DLQ; librdkafka
//! invia periodicamente al broker gli offset registrati. Consegna almeno una volta, un messaggio alla volta.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use async_trait::async_trait;
use futures::FutureExt;
use rdkafka::Message;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{BaseConsumer, CommitMode, Consumer, ConsumerContext, StreamConsumer};
use rdkafka::error::{KafkaError, RDKafkaErrorCode};
use rdkafka::message::BorrowedMessage;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

use super::dead_letter::{DeadLetterQueue, DeadLetterWriter, Forwarding};
use super::error::ConsumeError;
use crate::domain::exception::BoxError;

#[cfg(test)]
mod tests;

/// Attesa massima di un messaggio: limita anche il ritardo con cui il thread vede la richiesta di arresto.
const POLL_TIMEOUT: Duration = Duration::from_millis(200);
/// Pausa dopo un errore di consumo, per non riempire il log.
const ERROR_PAUSE: Duration = Duration::from_millis(500);
/// Ogni quanto si cercano topic nuovi; il default di librdkafka e' 5 minuti.
const METADATA_REFRESH_MS: &str = "3000";

/// Canale in ingresso, come `mp.messaging.incoming.<nome>` in `application.properties`.
#[derive(Debug, Clone, Copy)]
pub struct IncomingChannel {
    pub name: &'static str,
    pub topic: &'static str,
    pub group_id: &'static str,
    pub dead_letter_topic: &'static str,
}

/// Gestisce il valore di un record; un errore lo manda in DLQ.
pub trait RecordHandler: Send + Sync {
    fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError>;
}

/// Versione reattiva di `RecordHandler`.
#[async_trait]
pub trait ReactiveRecordHandler: Send + Sync {
    async fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError>;
}

/// Si completa quando il consumer ha confermato gli offset e lasciato il gruppo.
pub type Stopped = oneshot::Receiver<()>;

impl IncomingChannel {
    /// Configurazione del consumer di questo canale.
    pub fn client_config(&self, bootstrap_servers: &str) -> ClientConfig {
        let mut config = ClientConfig::new();
        config
            .set("bootstrap.servers", bootstrap_servers)
            .set("group.id", self.group_id)
            .set("auto.offset.reset", "earliest")
            // Il commit automatico invia solo gli offset registrati da `settle`
            .set("enable.auto.commit", "true")
            .set("enable.auto.offset.store", "false")
            // Come il client Java: un topic mancante viene creato, se il broker lo permette
            .set("allow.auto.create.topics", "true")
            .set("topic.metadata.refresh.interval.ms", METADATA_REFRESH_MS);
        config
    }

    fn dead_letters(&self, writer: Arc<dyn DeadLetterWriter>) -> DeadLetterQueue {
        DeadLetterQueue::new(self.dead_letter_topic, writer)
    }

    /// Consuma su un thread dedicato, come `@Blocking`. Va chiamata dentro il runtime.
    pub fn start_blocking(
        &self,
        config: &ClientConfig,
        handler: Arc<dyn RecordHandler>,
        writer: Arc<dyn DeadLetterWriter>,
        stop: CancellationToken,
    ) -> Result<Stopped, BoxError> {
        let consumer: BaseConsumer = config.create()?;
        consumer.subscribe(&[self.topic])?;
        let dead_letters = self.dead_letters(writer);
        let runtime = Handle::current();
        let (stopped, on_stopped) = oneshot::channel();
        thread::Builder::new()
            .name(self.name.into())
            .spawn(move || {
                run_blocking(&consumer, handler.as_ref(), &dead_letters, &stop, &runtime);
                close(consumer);
                let _ = stopped.send(());
            })?;
        Ok(on_stopped)
    }

    /// Consuma in un task del runtime, come un consumer `Uni<Void>`.
    pub fn start_reactive(
        &self,
        config: &ClientConfig,
        handler: Arc<dyn ReactiveRecordHandler>,
        writer: Arc<dyn DeadLetterWriter>,
        stop: CancellationToken,
    ) -> Result<Stopped, BoxError> {
        let consumer: StreamConsumer = config.create()?;
        consumer.subscribe(&[self.topic])?;
        let dead_letters = self.dead_letters(writer);
        let (stopped, on_stopped) = oneshot::channel();
        tokio::spawn(async move {
            run_reactive(&consumer, handler.as_ref(), &dead_letters, &stop).await;
            // La chiusura blocca il thread finche' il broker non risponde: non deve fermare il runtime
            thread::spawn(move || {
                close(consumer);
                let _ = stopped.send(());
            });
        });
        Ok(on_stopped)
    }
}

fn run_blocking(
    consumer: &BaseConsumer,
    handler: &dyn RecordHandler,
    dead_letters: &DeadLetterQueue,
    stop: &CancellationToken,
    runtime: &Handle,
) {
    while !stop.is_cancelled() {
        let message = match consumer.poll(POLL_TIMEOUT) {
            None => continue,
            Some(Err(error)) => {
                runtime.block_on(pause_after(&error, stop));
                continue;
            }
            Some(Ok(message)) => message,
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| handler.handle(message.payload())))
            .unwrap_or_else(|panic| Err(ConsumeError::from_panic(panic)));
        runtime.block_on(settle(consumer, &message, outcome, dead_letters, stop));
    }
}

async fn run_reactive(
    consumer: &StreamConsumer,
    handler: &dyn ReactiveRecordHandler,
    dead_letters: &DeadLetterQueue,
    stop: &CancellationToken,
) {
    loop {
        // L'arresto si osserva solo tra un messaggio e l'altro: quello in corso arriva in fondo
        let received = tokio::select! {
            biased;
            () = stop.cancelled() => return,
            received = consumer.recv() => received,
        };
        let message = match received {
            Err(error) => {
                pause_after(&error, stop).await;
                continue;
            }
            Ok(message) => message,
        };
        let outcome = AssertUnwindSafe(handler.handle(message.payload()))
            .catch_unwind()
            .await
            .unwrap_or_else(|panic| Err(ConsumeError::from_panic(panic)));
        settle(consumer, &message, outcome, dead_letters, stop).await;
    }
}

/// Registra l'offset del messaggio gestito, dopo averlo spostato in DLQ se la gestione e' fallita.
///
/// Se la DLQ non conferma prima dell'arresto l'offset resta fermo. Accade solo con `stop` annullato, quindi il
/// ciclo termina senza passare al messaggio successivo.
async fn settle<C: ConsumerContext>(
    consumer: &impl Consumer<C>,
    message: &BorrowedMessage<'_>,
    outcome: Result<(), ConsumeError>,
    dead_letters: &DeadLetterQueue,
    stop: &CancellationToken,
) {
    let (topic, partition, offset) = (message.topic(), message.partition(), message.offset());
    if let Err(error) = outcome {
        if let ConsumeError::Invalid { violations, .. } = &error {
            tracing::warn!(topic, partition, offset, ?violations, "Vincoli violati");
        }
        tracing::error!(topic, partition, offset, %error, "Messaggio non gestito, va in DLQ");
        if dead_letters.forward(message, &error, stop).await == Forwarding::Interrupted {
            tracing::warn!(
                topic,
                partition,
                offset,
                "Arresto prima della conferma della DLQ"
            );
            return;
        }
    }
    // Fallisce se la partizione e' passata a un altro consumer, che rileggera' il messaggio
    if let Err(error) = consumer.store_offset_from_message(message) {
        tracing::warn!(topic, partition, offset, %error, "Offset non registrato");
    }
}

/// Un errore di consumo non ferma il canale: librdkafka si ricollega e ritrova i topic da sola.
async fn pause_after(error: &KafkaError, stop: &CancellationToken) {
    if error.rdkafka_error_code() == Some(RDKafkaErrorCode::UnknownTopicOrPartition) {
        tracing::warn!(%error, "Topic non ancora disponibile");
    } else {
        tracing::error!(%error, "Errore di consumo");
    }
    tokio::select! {
        () = sleep(ERROR_PAUSE) => {}
        () = stop.cancelled() => {}
    }
}

/// Conferma gli offset registrati e lascia il gruppo (al rilascio del consumer).
fn close<C: ConsumerContext>(consumer: impl Consumer<C>) {
    match consumer.commit_consumer_state(CommitMode::Sync) {
        Ok(()) | Err(KafkaError::ConsumerCommit(RDKafkaErrorCode::NoOffset)) => {}
        Err(error) => tracing::error!(%error, "Commit finale degli offset fallito"),
    }
}

//! Dead letter queue, con gli header di SmallRye.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use rdkafka::Message;
use rdkafka::message::{BorrowedMessage, Header, Headers, OwnedHeaders};
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

use super::error::ConsumeError;
use crate::adapter::outbound::messaging::kafka::producer::{KafkaProducer, OutgoingRecord};
use crate::domain::exception::BoxError;

const FIRST_RETRY_DELAY: Duration = Duration::from_millis(500);
const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);
/// Quanto si attende ancora, dopo la richiesta di arresto, una scrittura gia' iniziata.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// Scrittura confermata su un topic; un trait per simulare i guasti nei test.
#[async_trait]
pub trait DeadLetterWriter: Send + Sync {
    async fn write(&self, record: OutgoingRecord<'_>) -> Result<(), BoxError>;
}

#[async_trait]
impl DeadLetterWriter for KafkaProducer {
    async fn write(&self, record: OutgoingRecord<'_>) -> Result<(), BoxError> {
        self.send_and_wait(record).await
    }
}

/// Esito dello spostamento in DLQ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forwarding {
    Confirmed,
    /// Arresto richiesto prima della conferma: l'offset non deve avanzare, il messaggio sara' riconsegnato.
    Interrupted,
}

pub struct DeadLetterQueue {
    topic: &'static str,
    writer: Arc<dyn DeadLetterWriter>,
}

impl DeadLetterQueue {
    pub fn new(topic: &'static str, writer: Arc<dyn DeadLetterWriter>) -> Self {
        Self { topic, writer }
    }

    /// Scrive il messaggio originale in DLQ, riprovando finche' il broker non conferma.
    pub async fn forward(
        &self,
        message: &BorrowedMessage<'_>,
        error: &ConsumeError,
        stop: &CancellationToken,
    ) -> Forwarding {
        let record = OutgoingRecord {
            topic: self.topic,
            key: message.key(),
            payload: message.payload(),
            headers: Some(headers(message, error)),
        };
        let mut delay = FIRST_RETRY_DELAY;
        loop {
            let written = tokio::select! {
                result = self.writer.write(record.clone()) => result,
                () = grace_period(stop) => return Forwarding::Interrupted,
            };
            let Err(failure) = written else {
                return Forwarding::Confirmed;
            };
            tracing::error!(topic = self.topic, %failure, ?delay, "Scrittura in DLQ fallita, si riprova");
            tokio::select! {
                () = sleep(delay) => {}
                () = stop.cancelled() => return Forwarding::Interrupted,
            }
            delay = (delay * 2).min(MAX_RETRY_DELAY);
        }
    }
}

async fn grace_period(stop: &CancellationToken) {
    stop.cancelled().await;
    sleep(SHUTDOWN_GRACE).await;
}

/// Header `dead-letter-*`, seguiti da quelli del messaggio originale.
fn headers(message: &BorrowedMessage<'_>, error: &ConsumeError) -> OwnedHeaders {
    let mut headers = OwnedHeaders::new();
    let mut add = |key: &str, value: Option<&[u8]>| {
        headers = std::mem::take(&mut headers).insert(Header { key, value });
    };
    add(
        "dead-letter-exception-class-name",
        Some(error.kind().as_bytes()),
    );
    add("dead-letter-reason", Some(error.to_string().as_bytes()));
    if let Some((kind, cause)) = error.cause() {
        add("dead-letter-cause-class-name", Some(kind.as_bytes()));
        add("dead-letter-cause", Some(cause.as_bytes()));
    }
    add("dead-letter-topic", Some(message.topic().as_bytes()));
    add(
        "dead-letter-partition",
        Some(message.partition().to_string().as_bytes()),
    );
    add(
        "dead-letter-offset",
        Some(message.offset().to_string().as_bytes()),
    );
    if let Some(originals) = message.headers() {
        for original in originals.iter() {
            add(original.key, original.value);
        }
    }
    headers
}

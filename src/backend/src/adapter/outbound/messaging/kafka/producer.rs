//! Client Kafka di uscita, unico per tutta l'applicazione, e relativo check di readiness.

use std::time::Duration;

use async_trait::async_trait;
use rdkafka::client::ClientContext;
use rdkafka::config::ClientConfig;
use rdkafka::error::KafkaError;
use rdkafka::message::OwnedHeaders;
use rdkafka::producer::{BaseRecord, DeliveryResult, Producer, ProducerContext, ThreadedProducer};
use tokio::sync::oneshot;
use tokio::task;

use crate::adapter::inbound::health::ReadinessCheck;
use crate::domain::exception::BoxError;

/// Come `delivery.timeout.ms` del client Java: oltre, l'invio e' fallito.
const DELIVERY_TIMEOUT_MS: &str = "120000";
/// Come `close-timeout` di SmallRye.
const FLUSH_TIMEOUT: Duration = Duration::from_secs(10);
/// Piu' breve della scadenza dell'endpoint di health, che cosi' riceve la causa.
const READINESS_TIMEOUT: Duration = Duration::from_secs(2);

type DeliveryCallback = Box<dyn FnOnce(Result<(), KafkaError>) + Send + Sync>;

/// Consegna l'esito di ogni invio a chi l'ha chiesto, sul thread del producer.
struct DeliveryContext;

impl ClientContext for DeliveryContext {}

impl ProducerContext for DeliveryContext {
    type DeliveryOpaque = Box<DeliveryCallback>;

    fn delivery(&self, result: &DeliveryResult<'_>, callback: Self::DeliveryOpaque) {
        callback(match result {
            Ok(_) => Ok(()),
            Err((error, _)) => Err(error.clone()),
        });
    }
}

/// Record da inviare, con chiave e valore gia' serializzati.
#[derive(Debug, Clone)]
pub struct OutgoingRecord<'a> {
    pub topic: &'a str,
    pub key: Option<&'a [u8]>,
    pub payload: Option<&'a [u8]>,
    pub headers: Option<OwnedHeaders>,
}

/// I cloni condividono lo stesso client.
#[derive(Clone)]
pub struct KafkaProducer(ThreadedProducer<DeliveryContext>);

impl KafkaProducer {
    /// La connessione avviene in background: l'applicazione parte anche se il broker non risponde.
    pub fn connect(bootstrap_servers: &str) -> Result<Self, BoxError> {
        let producer = ClientConfig::new()
            .set("bootstrap.servers", bootstrap_servers)
            .set("message.timeout.ms", DELIVERY_TIMEOUT_MS)
            // Stessa partizione per la stessa chiave anche rispetto ai producer Java
            .set("partitioner", "murmur2_random")
            .create_with_context(DeliveryContext)?;
        Ok(Self(producer))
    }

    /// Accoda il record e ritorna subito. `on_result` riceve l'esito una sola volta, da un altro thread: non deve
    /// bloccare.
    pub fn send(
        &self,
        record: OutgoingRecord<'_>,
        on_result: impl FnOnce(Result<(), KafkaError>) + Send + Sync + 'static,
    ) {
        let callback: DeliveryCallback = Box::new(on_result);
        let mut outgoing: BaseRecord<'_, [u8], [u8], _> =
            BaseRecord::with_opaque_to(record.topic, Box::new(callback));
        outgoing.key = record.key;
        outgoing.payload = record.payload;
        outgoing.headers = record.headers;
        if let Err((error, rejected)) = self.0.send(outgoing) {
            (rejected.delivery_opaque)(Err(error));
        }
    }

    /// Invia e attende la conferma del broker.
    pub async fn send_and_wait(&self, record: OutgoingRecord<'_>) -> Result<(), BoxError> {
        let (sender, receiver) = oneshot::channel();
        self.send(record, move |result| {
            // Il ricevente manca se il chiamante ha smesso di attendere
            let _ = sender.send(result);
        });
        Ok(receiver.await??)
    }

    /// Attende gli invii in corso, entro `FLUSH_TIMEOUT`.
    pub async fn flush(&self) -> Result<(), BoxError> {
        let producer = self.0.clone();
        Ok(task::spawn_blocking(move || producer.flush(FLUSH_TIMEOUT)).await??)
    }
}

/// Readiness di Kafka: almeno un broker risponde.
pub struct KafkaReadiness(pub KafkaProducer);

#[async_trait]
impl ReadinessCheck for KafkaReadiness {
    fn name(&self) -> &'static str {
        "Kafka connection health check"
    }

    async fn check(&self) -> Result<(), String> {
        let producer = self.0.0.clone();
        // librdkafka attende la risposta bloccando il thread
        task::spawn_blocking(move || producer.client().fetch_metadata(None, READINESS_TIMEOUT))
            .await
            .map_err(|e| e.to_string())?
            .map(drop)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use rdkafka::mocking::MockCluster;

    use super::*;

    #[tokio::test]
    async fn readiness_follows_the_broker() {
        let cluster = MockCluster::new(1).unwrap();
        let up = KafkaReadiness(KafkaProducer::connect(&cluster.bootstrap_servers()).unwrap());
        up.check().await.unwrap();

        let down = KafkaReadiness(KafkaProducer::connect("127.0.0.1:1").unwrap());
        let started = Instant::now();
        assert!(down.check().await.is_err());
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[tokio::test]
    async fn refused_record_reports_the_failure_once() {
        let cluster = MockCluster::new(1).unwrap();
        let producer = KafkaProducer::connect(&cluster.bootstrap_servers()).unwrap();
        let payload = vec![0; 2_000_000];
        let record = OutgoingRecord {
            topic: "events",
            key: Some(b"K"),
            payload: Some(&payload),
            headers: None,
        };
        assert!(producer.send_and_wait(record).await.is_err());
    }
}

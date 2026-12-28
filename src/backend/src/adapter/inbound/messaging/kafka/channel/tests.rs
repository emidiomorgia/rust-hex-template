//! Test aggiuntivi: in Java offset, DLQ e arresto erano di SmallRye. Usano il broker simulato di librdkafka, senza
//! Docker, e valgono per entrambi gli stack.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

use rdkafka::message::{Header, Headers, OwnedHeaders, OwnedMessage};
use rdkafka::mocking::MockCluster;
use rdkafka::producer::DefaultProducerContext;
use rdkafka::topic_partition_list::{Offset, TopicPartitionList};
use rdkafka::types::RDKafkaRespErr;

use super::*;
use crate::adapter::outbound::messaging::kafka::producer::{KafkaProducer, OutgoingRecord};
use crate::domain::exception::DomainError;

const CHANNEL: IncomingChannel = IncomingChannel {
    name: "test",
    topic: "in",
    group_id: "group",
    dead_letter_topic: "in.dlq",
};
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Copy)]
enum Stack {
    Blocking,
    Reactive,
}

const STACKS: [Stack; 2] = [Stack::Blocking, Stack::Reactive];

type Behaviour = dyn Fn(&[u8]) -> Result<(), ConsumeError> + Send + Sync;

/// Handler dei due stack: annota i messaggi ricevuti e poi applica il comportamento del test.
#[derive(Clone)]
struct Recorder {
    seen: Arc<Mutex<Vec<String>>>,
    behaviour: Arc<Behaviour>,
}

impl Recorder {
    fn new(behaviour: impl Fn(&[u8]) -> Result<(), ConsumeError> + Send + Sync + 'static) -> Self {
        Self {
            seen: Arc::default(),
            behaviour: Arc::new(behaviour),
        }
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    fn receive(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError> {
        let payload = payload.unwrap_or_default();
        let text = String::from_utf8_lossy(payload).into_owned();
        self.seen.lock().unwrap().push(text);
        (self.behaviour)(payload)
    }
}

impl RecordHandler for Recorder {
    fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError> {
        self.receive(payload)
    }
}

#[async_trait]
impl ReactiveRecordHandler for Recorder {
    async fn handle(&self, payload: Option<&[u8]>) -> Result<(), ConsumeError> {
        self.receive(payload)
    }
}

/// DLQ guasta: le prime `failures` scritture falliscono, le altre arrivano al broker.
struct FlakyWriter {
    failures: Mutex<usize>,
    producer: KafkaProducer,
}

#[async_trait]
impl DeadLetterWriter for FlakyWriter {
    async fn write(&self, record: OutgoingRecord<'_>) -> Result<(), BoxError> {
        {
            let mut failures = self.failures.lock().unwrap();
            if *failures > 0 {
                *failures -= 1;
                return Err("DLQ non raggiungibile".into());
            }
        }
        self.producer.send_and_wait(record).await
    }
}

/// DLQ che non risponde mai.
struct HangingWriter;

#[async_trait]
impl DeadLetterWriter for HangingWriter {
    async fn write(&self, _record: OutgoingRecord<'_>) -> Result<(), BoxError> {
        std::future::pending().await
    }
}

struct Broker {
    cluster: MockCluster<'static, DefaultProducerContext>,
    servers: String,
    producer: KafkaProducer,
}

struct Running {
    stop: CancellationToken,
    stopped: Stopped,
}

impl Running {
    /// Arresta il consumer e restituisce il tempo impiegato.
    async fn stop(self) -> Duration {
        let started = Instant::now();
        self.stop.cancel();
        tokio::time::timeout(TIMEOUT, self.stopped)
            .await
            .expect("consumer fermo")
            .unwrap();
        started.elapsed()
    }
}

impl Broker {
    fn new() -> Self {
        let cluster = MockCluster::new(1).unwrap();
        for topic in [CHANNEL.topic, CHANNEL.dead_letter_topic] {
            cluster.create_topic(topic, 1, 1).unwrap();
        }
        let servers = cluster.bootstrap_servers();
        let producer = KafkaProducer::connect(&servers).unwrap();
        Self {
            cluster,
            servers,
            producer,
        }
    }

    async fn produce(&self, payload: &[u8]) {
        let record = OutgoingRecord {
            topic: CHANNEL.topic,
            key: Some(b"K"),
            payload: Some(payload),
            headers: None,
        };
        self.producer.send_and_wait(record).await.unwrap();
    }

    fn start(&self, stack: Stack, handler: &Recorder) -> Running {
        self.start_with(stack, handler, Arc::new(self.producer.clone()))
    }

    fn start_with(
        &self,
        stack: Stack,
        handler: &Recorder,
        writer: Arc<dyn DeadLetterWriter>,
    ) -> Running {
        let mut config = CHANNEL.client_config(&self.servers);
        // Quando un membro lascia il gruppo il broker simulato attende la scadenza della sessione prima di
        // accettarne un altro (uno vero no): si accorcia per non rallentare i test con un riavvio
        config
            .set("session.timeout.ms", "3000")
            .set("heartbeat.interval.ms", "500");
        let stop = CancellationToken::new();
        let handler = Arc::new(handler.clone());
        let stopped = match stack {
            Stack::Blocking => CHANNEL.start_blocking(&config, handler, writer, stop.clone()),
            Stack::Reactive => CHANNEL.start_reactive(&config, handler, writer, stop.clone()),
        };
        Running {
            stop,
            stopped: stopped.unwrap(),
        }
    }

    /// Prossimo offset confermato dal gruppo; `None` se non ha mai confermato nulla.
    async fn committed(&self) -> Option<i64> {
        let config = CHANNEL.client_config(&self.servers);
        tokio::task::spawn_blocking(move || {
            let consumer: BaseConsumer = config.create().unwrap();
            let mut partitions = TopicPartitionList::new();
            partitions.add_partition(CHANNEL.topic, 0);
            let offsets = consumer.committed_offsets(partitions, TIMEOUT).unwrap();
            match offsets.elements()[0].offset() {
                Offset::Offset(offset) => Some(offset),
                _ => None,
            }
        })
        .await
        .unwrap()
    }

    /// Primo messaggio della DLQ.
    async fn first_dead_letter(&self) -> OwnedMessage {
        let mut config = CHANNEL.client_config(&self.servers);
        config.set("group.id", "dlq-reader");
        let consumer: StreamConsumer = config.create().unwrap();
        consumer.subscribe(&[CHANNEL.dead_letter_topic]).unwrap();
        let message = tokio::time::timeout(TIMEOUT, consumer.recv())
            .await
            .expect("messaggio in DLQ")
            .unwrap()
            .detach();
        tokio::task::spawn_blocking(move || drop(consumer))
            .await
            .unwrap();
        message
    }
}

async fn eventually(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < TIMEOUT, "mai accaduto: {what}");
        sleep(Duration::from_millis(20)).await;
    }
}

fn db_down() -> ConsumeError {
    DomainError::infrastructure("db down").into()
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_message_reaches_the_dlq_unchanged() {
    for stack in STACKS {
        let broker = Broker::new();
        // Ne' il corpo ne' la chiave sono testo valido
        let (key, payload) = (b"\xfeK".as_slice(), b"\xff\x00{ non json".as_slice());
        let origin = OwnedHeaders::new().insert(Header {
            key: "origin",
            value: Some("pim"),
        });
        let record = OutgoingRecord {
            topic: CHANNEL.topic,
            key: Some(key),
            payload: Some(payload),
            headers: Some(origin),
        };
        broker.producer.send_and_wait(record).await.unwrap();
        let running = broker.start(stack, &Recorder::new(|_| Err(db_down())));

        let dead = broker.first_dead_letter().await;
        running.stop().await;

        assert_eq!(dead.key(), Some(key), "{stack:?}");
        assert_eq!(dead.payload(), Some(payload), "{stack:?}");
        let headers: BTreeMap<_, _> = dead
            .headers()
            .unwrap()
            .iter()
            .map(|h| (h.key, std::str::from_utf8(h.value.unwrap()).unwrap()))
            .collect();
        let expected = BTreeMap::from([
            ("dead-letter-exception-class-name", "INTERNAL_ERROR"),
            ("dead-letter-reason", "db down"),
            ("dead-letter-cause-class-name", "INFRASTRUCTURE"),
            ("dead-letter-cause", "db down"),
            ("dead-letter-topic", "in"),
            ("dead-letter-partition", "0"),
            ("dead-letter-offset", "0"),
            ("origin", "pim"),
        ]);
        assert_eq!(headers, expected, "{stack:?}");
        assert_eq!(broker.committed().await, Some(1), "{stack:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn shutdown_completes_the_current_message_and_restart_resumes_from_the_next() {
    for stack in STACKS {
        let broker = Broker::new();
        broker.produce(b"A").await;
        broker.produce(b"B").await;
        let slow = Recorder::new(|_| {
            thread::sleep(Duration::from_secs(1));
            Ok(())
        });
        let running = broker.start(stack, &slow);
        eventually("A in corso", || slow.seen() == ["A"]).await;
        assert_eq!(broker.committed().await, None, "{stack:?}");

        running.stop().await;
        assert_eq!(slow.seen(), ["A"], "{stack:?}");
        assert_eq!(broker.committed().await, Some(1), "{stack:?}");

        let next = Recorder::new(|_| Ok(()));
        let running = broker.start(stack, &next);
        eventually("B gestito", || !next.seen().is_empty()).await;
        running.stop().await;
        assert_eq!(next.seen(), ["B"], "{stack:?}");
        assert_eq!(broker.committed().await, Some(2), "{stack:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn dlq_failure_is_retried_before_moving_on() {
    for stack in STACKS {
        let broker = Broker::new();
        broker.produce(b"bad").await;
        broker.produce(b"good").await;
        let writer = Arc::new(FlakyWriter {
            failures: Mutex::new(2),
            producer: broker.producer.clone(),
        });
        let handler = Recorder::new(|payload| match payload {
            b"bad" => Err(db_down()),
            _ => Ok(()),
        });
        let running = broker.start_with(stack, &handler, writer.clone());

        eventually("bad gestito", || !handler.seen().is_empty()).await;
        eventually("good gestito", || handler.seen().len() == 2).await;
        assert_eq!(*writer.failures.lock().unwrap(), 0, "{stack:?}");
        assert_eq!(
            broker.first_dead_letter().await.payload(),
            Some(&b"bad"[..])
        );
        running.stop().await;
        assert_eq!(handler.seen(), ["bad", "good"], "{stack:?}");
        assert_eq!(broker.committed().await, Some(2), "{stack:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unavailable_dlq_neither_blocks_shutdown_nor_loses_the_message() {
    for stack in STACKS {
        let broker = Broker::new();
        broker.produce(b"bad").await;
        let writers: [Arc<dyn DeadLetterWriter>; 2] = [
            Arc::new(HangingWriter),
            Arc::new(FlakyWriter {
                failures: Mutex::new(usize::MAX),
                producer: broker.producer.clone(),
            }),
        ];
        // A ogni riavvio il messaggio viene riconsegnato
        for writer in writers {
            let handler = Recorder::new(|_| Err(db_down()));
            let running = broker.start_with(stack, &handler, writer);
            eventually("bad ricevuto", || !handler.seen().is_empty()).await;

            assert!(running.stop().await < Duration::from_secs(10), "{stack:?}");
            assert_eq!(handler.seen(), ["bad"], "{stack:?}");
            assert_eq!(broker.committed().await, None, "{stack:?}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn handler_panic_does_not_stop_the_consumer() {
    for stack in STACKS {
        let broker = Broker::new();
        broker.produce(b"bad").await;
        broker.produce(b"good").await;
        let handler = Recorder::new(|payload| {
            assert_ne!(payload, b"bad", "panic di prova");
            Ok(())
        });
        let running = broker.start(stack, &handler);

        eventually("good gestito", || handler.seen() == ["bad", "good"]).await;
        assert_eq!(
            broker.first_dead_letter().await.payload(),
            Some(&b"bad"[..])
        );
        running.stop().await;
        assert_eq!(broker.committed().await, Some(2), "{stack:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn topic_created_after_startup_is_found_within_seconds() {
    for stack in STACKS {
        let broker = Broker::new();
        let unknown = RDKafkaRespErr::RD_KAFKA_RESP_ERR_UNKNOWN_TOPIC_OR_PART;
        broker.cluster.topic_error(CHANNEL.topic, unknown).unwrap();
        let handler = Recorder::new(|_| Ok(()));
        let running = broker.start(stack, &handler);
        sleep(Duration::from_secs(5)).await;

        let available = RDKafkaRespErr::RD_KAFKA_RESP_ERR_NO_ERROR;
        broker
            .cluster
            .topic_error(CHANNEL.topic, available)
            .unwrap();
        // Un producer nuovo, che non ha in cache l'assenza del topic
        let producer = KafkaProducer::connect(&broker.servers).unwrap();
        let record = OutgoingRecord {
            topic: CHANNEL.topic,
            key: None,
            payload: Some(b"A"),
            headers: None,
        };
        producer.send_and_wait(record).await.unwrap();

        let created = Instant::now();
        eventually("A gestito", || handler.seen() == ["A"]).await;
        assert!(created.elapsed() < Duration::from_secs(12), "{stack:?}");
        running.stop().await;
    }
}

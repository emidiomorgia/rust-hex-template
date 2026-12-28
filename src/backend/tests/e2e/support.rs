use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use bigdecimal::BigDecimal;
use catalog::config::{App, Settings};
use rdkafka::Message;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{BaseConsumer, Consumer};
use rdkafka::producer::{FutureProducer, FutureRecord};
use reqwest::{Client, Method, StatusCode};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::common::{RUNTIME, start_mongo, start_postgres};
use crate::kafka::start_kafka;

pub struct TestApp {
    pub base_url: String,
    pub kafka_bootstrap_servers: String,
    /// Per avviare un'altra applicazione sugli stessi database.
    pub settings: Settings,
}

/// Applicazione condivisa da tutti i test del binario.
pub static APP: LazyLock<TestApp> = LazyLock::new(|| {
    // Un altro thread: qui potremmo essere gia' dentro il runtime di un test
    std::thread::spawn(|| RUNTIME.block_on(start()))
        .join()
        .expect("application started")
});

async fn start() -> TestApp {
    let (database_url, mongo_url, kafka) =
        tokio::join!(start_postgres(), start_mongo(), start_kafka());
    let settings = Settings {
        http_addr: ([127, 0, 0, 1], 0).into(),
        database_url,
        mongo_url,
        kafka_bootstrap_servers: kafka.clone(),
        cors_origins: vec!["http://localhost:5173".into()],
        insights_timeout: Duration::from_secs(10),
        max_customer_share: "0.5".parse::<BigDecimal>().expect("decimal"),
    };
    let app = App::start(&settings).await.expect("application");
    let listener = TcpListener::bind(settings.http_addr)
        .await
        .expect("listener");
    let base_url = format!("http://{}", listener.local_addr().expect("address"));
    tokio::spawn(app.serve(listener));
    TestApp {
        base_url,
        kafka_bootstrap_servers: kafka,
        settings,
    }
}

/// Risposta letta per intero; `json` e' `Null` se il corpo e' vuoto o non e' JSON.
pub struct TestResponse {
    pub status: StatusCode,
    pub location: Option<String>,
    pub content_type: Option<String>,
    pub text: String,
    pub json: Value,
}

/// Esegue una richiesta sul path indicato, con querystring e corpo JSON facoltativi.
pub async fn call(
    method: Method,
    path: &str,
    query: &[(&str, &str)],
    body: Option<&Value>,
) -> TestResponse {
    let url = format!("{}{path}", APP.base_url);
    let mut request = Client::new().request(method, url).query(query);
    if let Some(body) = body {
        request = request.json(body);
    }
    let response = request.send().await.expect("response");
    let header = |name: &str| {
        let value = response.headers().get(name)?;
        Some(value.to_str().expect("ascii header").to_owned())
    };
    let (location, content_type) = (header("location"), header("content-type"));
    let status = response.status();
    let text = response.text().await.expect("body");
    let json = serde_json::from_str(&text).unwrap_or(Value::Null);
    TestResponse {
        status,
        location,
        content_type,
        text,
        json,
    }
}

pub async fn get(path: &str) -> TestResponse {
    call(Method::GET, path, &[], None).await
}

pub async fn get_with(path: &str, query: &[(&str, &str)]) -> TestResponse {
    call(Method::GET, path, query, None).await
}

pub async fn post(path: &str, body: &Value) -> TestResponse {
    call(Method::POST, path, &[], Some(body)).await
}

pub async fn put(path: &str, body: &Value) -> TestResponse {
    call(Method::PUT, path, &[], Some(body)).await
}

pub async fn patch(path: &str, body: &Value) -> TestResponse {
    call(Method::PATCH, path, &[], Some(body)).await
}

pub async fn delete(path: &str) -> TestResponse {
    call(Method::DELETE, path, &[], None).await
}

/// Valore univoco, per non interferire con i dati degli altri test.
pub fn unique(prefix: &str) -> String {
    format!("{prefix}-{}", &uuid::Uuid::new_v4().to_string()[..8])
}

/// Attesa massima degli esiti asincroni, come nei test Java.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Equivalente di `await().atMost(TIMEOUT).until(...)`.
pub async fn wait_until(what: &str, condition: impl AsyncFn() -> bool) {
    let started = Instant::now();
    while !condition().await {
        assert!(started.elapsed() < TIMEOUT, "mai accaduto: {what}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Invia un record di testo e attende la conferma del broker.
pub async fn produce(topic: &str, key: &str, value: &str) {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", &APP.kafka_bootstrap_servers)
        .create()
        .expect("producer");
    let record = FutureRecord::to(topic).key(key).payload(value);
    producer.send(record, TIMEOUT).await.expect("delivery");
}

/// Legge un topic dall'inizio, in background, con un gruppo proprio. Si ferma al rilascio.
pub struct TopicReader {
    records: Arc<Mutex<Vec<(String, String)>>>,
    _stop: DropGuard,
}

impl TopicReader {
    pub fn start(topic: &str) -> Self {
        Self::start_on(&APP.kafka_bootstrap_servers, topic)
    }

    pub fn start_on(bootstrap_servers: &str, topic: &str) -> Self {
        let consumer: BaseConsumer = ClientConfig::new()
            .set("bootstrap.servers", bootstrap_servers)
            .set("group.id", unique("reader"))
            .set("auto.offset.reset", "earliest")
            .set("allow.auto.create.topics", "true")
            .set("topic.metadata.refresh.interval.ms", "1000")
            .create()
            .expect("consumer");
        consumer.subscribe(&[topic]).expect("subscription");
        let stop = CancellationToken::new();
        let records: Arc<Mutex<Vec<_>>> = Arc::default();
        let (stopped, sink) = (stop.clone(), Arc::clone(&records));
        std::thread::spawn(move || {
            while !stopped.is_cancelled() {
                // Un errore (es. topic non ancora creato) e' transitorio
                if let Some(Ok(message)) = consumer.poll(Duration::from_millis(100)) {
                    let text = |bytes: Option<&[u8]>| {
                        String::from_utf8_lossy(bytes.unwrap_or_default()).into_owned()
                    };
                    let record = (text(message.key()), text(message.payload()));
                    sink.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(record);
                }
            }
        });
        Self {
            records,
            _stop: stop.drop_guard(),
        }
    }

    pub fn len(&self) -> usize {
        self.records
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Valori di tutti i record, in ordine di arrivo.
    pub fn values(&self) -> Vec<String> {
        let records = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        records.iter().map(|(_, value)| value.clone()).collect()
    }

    /// Valori dei record con la chiave indicata, in ordine di arrivo.
    pub fn with_key(&self, key: &str) -> Vec<String> {
        let records = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        let matching = records.iter().filter(|(k, _)| k == key);
        matching.map(|(_, value)| value.clone()).collect()
    }
}

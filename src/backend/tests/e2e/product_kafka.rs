//! Porting di `ProductKafkaE2ETest`: Kafka -> consumer -> handler -> PostgreSQL, e REST/handler -> publisher ->
//! Kafka. Gli scenari sono condivisi con `reactive_product_kafka`: cambiano solo i topic e il path REST.

use std::time::{Duration, Instant};

use catalog::config::{App, Settings};
use rdkafka::mocking::MockCluster;
use reqwest::Client;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::time::timeout;
use uuid::Uuid;

use crate::support::{APP, TopicReader, get_with, post, produce, unique, wait_until};

/// Uno dei due stack.
pub struct Stack {
    pub path: &'static str,
    pub in_topic: &'static str,
    pub out_topic: &'static str,
    pub dlq_topic: &'static str,
}

const STACK: Stack = Stack {
    path: "/api/v1/products",
    in_topic: "pim.product-imported.v1",
    out_topic: "catalog.product-created.v1",
    dlq_topic: "pim.product-imported.v1.dlq",
};

/// Attesa prima di concludere che un secondo evento non arriva.
const POLL_DELAY: Duration = Duration::from_secs(2);

fn imported_event(sku: &str, name: &str, price: &str) -> String {
    format!(
        r#"{{"eventId":"{}","eventType":"ProductImported","occurredAt":"2026-12-19T10:00:00Z",
 "data":{{"sku":"{sku}","name":"{name}","description":"importato","category":"{}",
         "price":{price},"stock":4,"active":true}}}}
"#,
        Uuid::new_v4(),
        sku.to_lowercase()
    )
}

impl Stack {
    /// Prodotti con categoria = sku in minuscolo (vedi `imported_event`): isola i dati del test.
    async fn products_of(&self, sku: &str) -> Value {
        let response = get_with(self.path, &[("category", &sku.to_lowercase())]).await;
        assert_eq!(response.status, 200, "{}", response.text);
        response.json
    }

    pub async fn imported_event_creates_product_and_emits_product_created(&self) {
        let sku = unique("IMP");
        let created = TopicReader::start(self.out_topic);

        produce(
            self.in_topic,
            &sku,
            &imported_event(&sku, "Mouse importato", "12.50"),
        )
        .await;

        wait_until("prodotto importato", async || {
            self.products_of(&sku).await["totalElements"] == 1
        })
        .await;
        let product = self.products_of(&sku).await["items"][0].clone();
        assert_eq!(product["sku"], sku.as_str());
        assert_eq!(product["name"], "Mouse importato");
        assert_eq!(product["stock"], 4);

        wait_until("evento emesso", async || created.with_key(&sku).len() == 1).await;
        let event: Value = serde_json::from_str(&created.with_key(&sku)[0]).unwrap();
        assert_eq!(event["eventType"], "ProductCreated");
        assert_eq!(event["data"]["id"], product["id"]);
    }

    pub async fn same_sku_imported_twice_creates_a_single_product(&self) {
        let sku = unique("DUP");
        let created = TopicReader::start(self.out_topic);

        produce(self.in_topic, &sku, &imported_event(&sku, "Primo", "1.00")).await;
        produce(
            self.in_topic,
            &sku,
            &imported_event(&sku, "Secondo", "2.00"),
        )
        .await;

        wait_until("evento emesso", async || created.with_key(&sku).len() == 1).await;
        // Il secondo evento e' processato dopo il primo (stessa partizione): a quel punto e' gia' stato scartato
        tokio::time::sleep(POLL_DELAY).await;
        wait_until("un solo prodotto", async || {
            let products = self.products_of(&sku).await;
            products["totalElements"] == 1 && products["items"][0]["name"] == "Primo"
        })
        .await;
        assert_eq!(created.with_key(&sku).len(), 1);
    }

    pub async fn rest_creation_emits_product_created_keyed_by_sku(&self) {
        let sku = unique("REST");
        let created = TopicReader::start(self.out_topic);

        let body = json!({"sku": sku, "name": "Tastiera", "category": "rest-kafka",
            "price": 49.90, "stock": 2, "active": true});
        let response = post(self.path, &body).await;
        assert_eq!(response.status, 201, "{}", response.text);

        wait_until("evento emesso", async || created.with_key(&sku).len() == 1).await;
        let event: Value = serde_json::from_str(&created.with_key(&sku)[0]).unwrap();
        assert_eq!(event["eventType"], "ProductCreated");
        assert!(response.json["id"].is_i64());
        assert_eq!(event["data"]["id"], response.json["id"]);
        assert_eq!(event["data"]["sku"], sku.as_str());
        assert_eq!(event["data"]["name"], "Tastiera");
    }

    pub async fn duplicate_rest_creation_does_not_emit_a_second_event(&self) {
        let sku = unique("REST409");
        let created = TopicReader::start(self.out_topic);
        let body = json!({"sku": sku, "name": "Monitor", "category": "rest-kafka",
            "price": 199.0, "stock": 1, "active": true});

        assert_eq!(post(self.path, &body).await.status, 201);
        assert_eq!(post(self.path, &body).await.status, 409);

        wait_until("evento emesso", async || created.with_key(&sku).len() == 1).await;
        tokio::time::sleep(POLL_DELAY).await;
        assert_eq!(created.with_key(&sku).len(), 1);
    }

    pub async fn invalid_event_goes_to_dead_letter_queue(&self) {
        let sku = unique("BAD");
        let dlq = TopicReader::start(self.dlq_topic);

        produce(
            self.in_topic,
            &sku,
            &imported_event(&sku, "Prezzo negativo", "-5"),
        )
        .await;

        wait_until("messaggio in DLQ", async || dlq.with_key(&sku).len() == 1).await;
        assert_eq!(self.products_of(&sku).await["totalElements"], 0);
    }

    pub async fn malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer(&self) {
        let bad = unique("MALFORMED");
        let good = unique("AFTER");
        let dlq = TopicReader::start(self.dlq_topic);

        produce(self.in_topic, &bad, "{ non e' json").await;
        let event = imported_event(&good, "Dopo il messaggio rotto", "3.00");
        produce(self.in_topic, &good, &event).await;

        wait_until("messaggio in DLQ", async || dlq.with_key(&bad).len() == 1).await;
        wait_until("messaggio successivo", async || {
            self.products_of(&good).await["totalElements"] == 1
        })
        .await;
    }
}

#[tokio::test]
async fn imported_event_creates_product_and_emits_product_created() {
    STACK
        .imported_event_creates_product_and_emits_product_created()
        .await;
}

#[tokio::test]
async fn same_sku_imported_twice_creates_a_single_product() {
    STACK
        .same_sku_imported_twice_creates_a_single_product()
        .await;
}

#[tokio::test]
async fn rest_creation_emits_product_created_keyed_by_sku() {
    STACK
        .rest_creation_emits_product_created_keyed_by_sku()
        .await;
}

#[tokio::test]
async fn duplicate_rest_creation_does_not_emit_a_second_event() {
    STACK
        .duplicate_rest_creation_does_not_emit_a_second_event()
        .await;
}

#[tokio::test]
async fn invalid_event_goes_to_dead_letter_queue() {
    STACK.invalid_event_goes_to_dead_letter_queue().await;
}

#[tokio::test]
async fn malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer() {
    STACK
        .malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer()
        .await;
}

/// Test aggiuntivo: avvia un'altra applicazione con il broker indicato, crea un prodotto, ne chiede l'arresto e
/// restituisce il tempo impiegato da `serve` a terminare.
async fn create_and_shut_down(kafka_bootstrap_servers: String) -> Duration {
    let settings = Settings {
        kafka_bootstrap_servers,
        ..APP.settings.clone()
    };
    let app = App::start(&settings).await.unwrap();
    let shutdown = app.shutdown_token();
    let listener = TcpListener::bind(settings.http_addr).await.unwrap();
    let url = format!("http://{}{}", listener.local_addr().unwrap(), STACK.path);
    let server = tokio::spawn(app.serve(listener));

    let body = json!({"sku": unique("STOP"), "name": "Cavo", "category": "rest-kafka",
        "price": 5.0, "stock": 1, "active": true});
    let asked = Instant::now();
    let response = Client::new().post(url).json(&body).send().await.unwrap();
    assert_eq!(response.status(), 201);
    assert!(asked.elapsed() < Duration::from_secs(5));

    let stopping = Instant::now();
    shutdown.cancel();
    let served = timeout(Duration::from_secs(40), server).await;
    served.expect("arresto").unwrap().unwrap();
    stopping.elapsed()
}

#[tokio::test(flavor = "multi_thread")]
async fn unreachable_broker_fails_neither_the_request_nor_the_shutdown() {
    // Il flush dell'evento non consegnabile dura al massimo 10 secondi
    let elapsed = create_and_shut_down("127.0.0.1:1".into()).await;
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn shutdown_waits_for_consumers_and_delivers_pending_events() {
    let broker = MockCluster::new(1).unwrap();
    let elapsed = create_and_shut_down(broker.bootstrap_servers()).await;
    assert!(elapsed < Duration::from_secs(10), "{elapsed:?}");

    let events = TopicReader::start_on(&broker.bootstrap_servers(), STACK.out_topic);
    wait_until("evento consegnato", async || events.len() == 1).await;
}

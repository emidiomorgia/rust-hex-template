//! Porting di `ReservationKafkaE2ETest`: un integration event per ogni operazione confermata.

use std::time::Duration;

use serde_json::{Value, json};

use crate::support::{TestResponse, TopicReader, delete, post, unique, wait_until};

const TOPIC: &str = "catalog.stock-reservation.v1";
/// Attesa prima di concludere che un evento in piu' non arriva.
const POLL_DELAY: Duration = Duration::from_secs(2);

fn events_of(reader: &TopicReader, sku: &str) -> Vec<Value> {
    let events = reader.values().into_iter();
    events
        .map(|value| serde_json::from_str::<Value>(&value).expect("json"))
        .filter(|event| event["data"]["sku"] == sku)
        .collect()
}

async fn place(sku: &str, customer: &str, quantity: i32) -> TestResponse {
    let body = json!({"sku": sku, "customerCode": customer, "quantity": quantity});
    post("/api/v1/ddd/reservations", &body).await
}

#[tokio::test]
async fn emits_one_event_per_committed_operation_and_none_on_rollback() {
    let sku = unique("KAFKA");
    let stock_item = json!({"sku": sku, "productName": "Mouse", "onHand": 100});
    let registered = post("/api/v1/ddd/stock-items", &stock_item).await;
    assert_eq!(registered.status, 201, "{}", registered.text);

    let events = TopicReader::start(TOPIC);
    let first = place(&sku, "A", 50).await;
    assert_eq!(first.status, 201, "{}", first.text);
    let id = first.json["id"].as_str().expect("id").to_owned();
    assert_eq!(place(&sku, "B", 50).await.status, 201);
    // Rollback nel secondo handler
    assert_eq!(place(&sku, "C", 10).await.status, 422);
    let cancelled = delete(&format!("/api/v1/ddd/reservations/{id}")).await;
    assert_eq!(cancelled.status, 204);

    wait_until("tre eventi", async || events_of(&events, &sku).len() >= 3).await;
    tokio::time::sleep(POLL_DELAY).await;
    let all = events_of(&events, &sku);
    assert_eq!(all.len(), 3);

    let of_first: Vec<&Value> = all
        .iter()
        .filter(|event| event["data"]["reservationId"] == id.as_str())
        .collect();
    let types: Vec<&Value> = of_first.iter().map(|event| &event["eventType"]).collect();
    assert_eq!(
        types,
        ["StockReservationConfirmed", "StockReservationCancelled"]
    );
    assert_eq!(of_first[0]["data"]["available"], 50);
    assert_eq!(of_first[1]["data"]["available"], 50);
}

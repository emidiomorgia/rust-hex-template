//! Porting di `ReservationResourceE2ETest`: sezione DDD + CQS su HTTP reale. Ogni test registra uno SKU univoco
//! con giacenza 100, quindi i test sono indipendenti.

use std::collections::HashMap;

use futures::future::join_all;
use serde_json::{Value, json};

use crate::support::{TestResponse, delete, get, get_with, patch, post, put, unique};

const RESERVATIONS: &str = "/api/v1/ddd/reservations";
const STOCK_ITEMS: &str = "/api/v1/ddd/stock-items";

struct Fixture {
    sku: String,
}

fn by_id(id: &str) -> String {
    format!("{RESERVATIONS}/{id}")
}

fn quantities(page: &Value) -> Vec<i64> {
    let items = page["items"].as_array().unwrap();
    items
        .iter()
        .map(|i| i["quantity"].as_i64().unwrap())
        .collect()
}

impl Fixture {
    async fn new() -> Self {
        let sku = unique("RES");
        let body = json!({"sku": sku, "productName": "Mouse", "onHand": 100});
        let response = post(STOCK_ITEMS, &body).await;
        assert_eq!(response.status, 201);
        assert_eq!(response.json["available"], 100);
        Self { sku }
    }

    async fn place(&self, customer: &str, quantity: i32) -> TestResponse {
        let body = json!({
            "sku": self.sku, "customerCode": customer, "quantity": quantity, "note": "nota",
        });
        post(RESERVATIONS, &body).await
    }

    async fn placed(&self, customer: &str, quantity: i32) -> String {
        let response = self.place(customer, quantity).await;
        assert_eq!(response.status, 201, "{}", response.text);
        response.json["id"].as_str().unwrap().to_owned()
    }

    async fn assert_allocated(&self, expected: i64) {
        let response = get_with(STOCK_ITEMS, &[("sku", &self.sku)]).await;
        assert_eq!(response.status, 200);
        let items = response.json["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["allocated"], expected);
        assert_eq!(items[0]["available"], 100 - expected);
    }

    async fn assert_reservations(&self, expected: i64) {
        let response = get_with(RESERVATIONS, &[("sku", &self.sku)]).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.json["totalElements"], expected);
    }
}

// ---------------------------------------------------------------- CRUD

#[tokio::test]
async fn post_saves_both_aggregates() {
    let fixture = Fixture::new().await;
    let response = fixture.place("C1", 10).await;
    assert_eq!(response.status, 201);
    assert!(
        response
            .location
            .unwrap()
            .contains(&format!("{RESERVATIONS}/"))
    );
    assert_eq!(response.json["sku"], fixture.sku);
    assert_eq!(response.json["productName"], "Mouse");
    assert_eq!(response.json["quantity"], 10);

    let found = get(&by_id(response.json["id"].as_str().unwrap())).await;
    assert_eq!(found.status, 200);
    assert_eq!(found.json["note"], "nota");
    fixture.assert_allocated(10).await;
}

#[tokio::test]
async fn put_and_patch_realign_the_stock() {
    let fixture = Fixture::new().await;
    let path = by_id(&fixture.placed("C1", 10).await);

    let response = put(&path, &json!({"quantity": 30})).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["quantity"], 30);
    assert!(response.json["note"].is_null());
    fixture.assert_allocated(30).await;

    let response = patch(&path, &json!({"quantity": 5})).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["quantity"], 5);
    fixture.assert_allocated(5).await;

    let response = patch(&path, &json!({"note": "solo nota"})).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["quantity"], 5);
    assert_eq!(response.json["note"], "solo nota");
    fixture.assert_allocated(5).await;
}

#[tokio::test]
async fn delete_releases_the_stock() {
    let fixture = Fixture::new().await;
    let path = by_id(&fixture.placed("C1", 10).await);
    assert_eq!(delete(&path).await.status, 204);
    fixture.assert_allocated(0).await;
    let response = get(&path).await;
    assert_eq!(response.status, 404);
    assert_eq!(response.json["code"], "RESERVATION_NOT_FOUND");
    assert_eq!(delete(&path).await.status, 404);
}

#[tokio::test]
async fn search_filters_sorts_and_pages() {
    let fixture = Fixture::new().await;
    let sku = fixture.sku.as_str();
    fixture.placed("ALFA", 3).await;
    fixture.placed("BETA", 7).await;
    fixture.placed("ALFA", 5).await;

    let query = [
        ("sku", sku),
        ("customerCode", "alfa"),
        ("sort", "quantity"),
        ("direction", "asc"),
    ];
    let response = get_with(RESERVATIONS, &query).await;
    assert_eq!(response.status, 200);
    assert_eq!(quantities(&response.json), [3, 5]);

    let query = [("sku", sku), ("sort", "quantity"), ("size", "2")];
    let response = get_with(RESERVATIONS, &query).await;
    assert_eq!(response.status, 200);
    assert_eq!(quantities(&response.json), [7, 5]);
    assert_eq!(response.json["totalElements"], 3);
    assert_eq!(response.json["totalPages"], 2);

    // "_" nel filtro e' un carattere, non il jolly di LIKE
    let response = get_with(RESERVATIONS, &[("sku", &sku.replace('-', "_"))]).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["totalElements"], 0);
}

#[tokio::test]
async fn invalid_requests_return_400() {
    let fixture = Fixture::new().await;
    assert_eq!(fixture.place("C1", 0).await.status, 400);
    let response = post(RESERVATIONS, &json!({"sku": fixture.sku})).await;
    assert_eq!(response.status, 400);
    let response = get_with(RESERVATIONS, &[("sort", "note")]).await;
    assert_eq!(response.status, 400);
    let response = get_with(STOCK_ITEMS, &[("size", "1000")]).await;
    assert_eq!(response.status, 400);
}

// ------------------------------------------------------ regole di dominio

#[tokio::test]
async fn unknown_sku_returns_404() {
    let sku = format!("NOPE-{}", unique("RES"));
    let body = json!({"sku": sku, "customerCode": "C1", "quantity": 1});
    let response = post(RESERVATIONS, &body).await;
    assert_eq!(response.status, 404);
    assert_eq!(response.json["code"], "STOCK_ITEM_NOT_FOUND");
}

#[tokio::test]
async fn customer_share_spans_all_the_reservations_of_the_customer() {
    let fixture = Fixture::new().await;
    fixture.placed("C1", 30).await;
    let response = fixture.place("C1", 21).await;
    assert_eq!(response.status, 422);
    assert_eq!(response.json["code"], "CUSTOMER_SHARE_EXCEEDED");
    fixture.assert_allocated(30).await;
    assert_eq!(fixture.place("C1", 20).await.status, 201);
    assert_eq!(fixture.place("C2", 50).await.status, 201);
}

#[tokio::test]
async fn failure_on_the_second_aggregate_rolls_back_the_first() {
    let fixture = Fixture::new().await;
    fixture.placed("A", 50).await;
    fixture.placed("B", 50).await;
    // La quota di C e' rispettata: fallisce StockItem, nell'handler del domain event
    let response = fixture.place("C", 10).await;
    assert_eq!(response.status, 422);
    assert_eq!(response.json["code"], "INSUFFICIENT_STOCK");
    fixture.assert_reservations(2).await;
    fixture.assert_allocated(100).await;
}

#[tokio::test]
async fn stock_item_rules() {
    let fixture = Fixture::new().await;
    fixture.placed("C1", 40).await;
    let path = format!("{STOCK_ITEMS}/{}", fixture.sku);

    let response = patch(&path, &json!({"onHand": 39})).await;
    assert_eq!(response.status, 422);
    assert_eq!(response.json["code"], "STOCK_BELOW_ALLOCATED");

    let response = patch(&path, &json!({"onHand": 60})).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["available"], 20);

    let body = json!({"sku": fixture.sku, "productName": "Altro", "onHand": 1});
    let response = post(STOCK_ITEMS, &body).await;
    assert_eq!(response.status, 409);
    assert_eq!(response.json["code"], "DUPLICATE_STOCK_ITEM");
}

// ----------------------------------------------------------- concorrenza

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_requests_never_break_the_customer_share() {
    let fixture = Fixture::new().await;
    let responses = join_all((0..12).map(|_| fixture.place("C1", 10))).await;
    let mut outcomes = HashMap::<u16, i64>::new();
    for response in responses {
        *outcomes.entry(response.status.as_u16()).or_default() += 1;
    }
    let count = |status| outcomes.get(&status).copied().unwrap_or(0);
    let created = count(201);
    assert_eq!(created + count(409) + count(422), 12, "{outcomes:?}");
    assert!((1..=5).contains(&created), "{outcomes:?}");
    fixture.assert_reservations(created).await;
    fixture.assert_allocated(created * 10).await;
}

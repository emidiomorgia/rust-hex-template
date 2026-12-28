//! Test aggiuntivi: regole sul corpo della richiesta che in Java erano del framework.

use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

use crate::support::APP;

async fn post_raw(path: &str, body: &'static str) -> (StatusCode, Value) {
    let request = Client::new()
        .post(format!("{}{path}", APP.base_url))
        .header("content-type", "application/json")
        .body(body);
    let response = request.send().await.unwrap();
    (response.status(), response.json().await.unwrap())
}

#[tokio::test]
async fn missing_or_null_body_is_a_constraint_violation() {
    let expected = json!([{"field": "create.request", "message": "must not be null"}]);
    for path in ["/api/v1/products", "/api/v1/suppliers"] {
        for body in ["", "null"] {
            let (status, json) = post_raw(path, body).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path} {body:?}");
            assert_eq!(json["violations"], expected, "{path} {body:?}");
        }
    }
}

#[tokio::test]
async fn malformed_body_returns_400() {
    let (status, _) = post_raw("/api/v1/products", "{\"sku\":").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

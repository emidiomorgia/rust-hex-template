//! Porting di `HealthAndOpenApiE2ETest`, con i path operativi scelti per la versione Rust.

use serde_json::Value;

use crate::support::get;

fn check_names(body: &Value) -> Vec<&str> {
    let checks = body["checks"].as_array().expect("checks");
    checks.iter().filter_map(|c| c["name"].as_str()).collect()
}

fn assert_ready_check(body: &Value, text: &str) {
    let names = check_names(body);
    assert!(names.iter().any(|n| n.contains(text)), "{names:?}");
}

#[tokio::test]
async fn liveness_is_up() {
    let response = get("/health/live").await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["status"], "UP");
    assert!(check_names(&response.json).contains(&"catalog-service"));
}

#[tokio::test]
async fn readiness_includes_database() {
    let response = get("/health/ready").await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["status"], "UP");
    assert_ready_check(&response.json, "Database connections health check");
}

#[tokio::test]
async fn readiness_includes_mongodb() {
    let response = get("/health/ready").await;
    assert_eq!(response.status, 200);
    assert_ready_check(&response.json, "MongoDB");
}

#[tokio::test]
async fn readiness_includes_kafka() {
    let response = get("/health/ready").await;
    assert_eq!(response.status, 200);
    assert_ready_check(&response.json, "Kafka");
}

#[tokio::test]
async fn startup_is_up() {
    let response = get("/health/started").await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["status"], "UP");
}

#[tokio::test]
async fn openapi_document_describes_products_and_suppliers_api() {
    let response = get("/openapi.json").await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["info"]["title"], "Catalog API");
    let paths = response.json["paths"].as_object().expect("paths");
    for path in [
        "/api/v1/products",
        "/api/v1/products/{id}",
        "/api/v1/suppliers",
        "/api/v1/suppliers/{id}",
        "/api/v1/category-insights/{category}",
        "/api/v1/reactive/products",
        "/api/v1/reactive/products/stream",
        "/api/v1/reactive/products/{id}",
        "/api/v1/reactive/suppliers",
        "/api/v1/reactive/suppliers/stream",
        "/api/v1/reactive/suppliers/{id}",
        "/api/v1/reactive/category-insights/{category}",
        "/api/v1/ddd/reservations",
        "/api/v1/ddd/reservations/{id}",
        "/api/v1/ddd/stock-items",
        "/api/v1/ddd/stock-items/{sku}",
    ] {
        assert!(paths.contains_key(path), "{path} mancante");
    }
}

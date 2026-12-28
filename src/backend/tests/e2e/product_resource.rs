//! Porting di `ProductResourceE2ETest`. Ogni test usa SKU e categoria univoci.

use serde_json::{Value, json};

use crate::support::{APP, delete, get, get_with, patch, post, put, unique};

const BASE: &str = "/api/v1/products";

fn product_body(
    sku: &str,
    name: &str,
    category: &str,
    price: f64,
    stock: i32,
    active: bool,
) -> Value {
    json!({
        "sku": sku,
        "name": name,
        "description": format!("descrizione di {name}"),
        "category": category,
        "price": price,
        "stock": stock,
        "active": active,
    })
}

async fn create(body: Value) -> i64 {
    let response = post(BASE, &body).await;
    assert_eq!(response.status, 201, "{}", response.text);
    response.json["id"].as_i64().expect("id")
}

fn by_id(id: i64) -> String {
    format!("{BASE}/{id}")
}

fn price(body: &Value) -> Option<f64> {
    body["price"].as_f64()
}

#[tokio::test]
async fn post_creates_product_and_returns_location() {
    let sku = unique("SKU");

    let response = post(
        BASE,
        &product_body(&sku, "Tastiera meccanica", "peripherals", 89.90, 25, true),
    )
    .await;

    assert_eq!(response.status, 201);
    let location = response.location.expect("Location");
    assert!(location.contains(&format!("{BASE}/")), "{location}");
    assert_eq!(
        location,
        format!("{}{BASE}/{}", APP.base_url, response.json["id"])
    );
    assert!(response.json["id"].is_i64());
    assert_eq!(response.json["sku"], sku.as_str());
    assert_eq!(price(&response.json), Some(89.90));
    assert_eq!(response.json["stock"], 25);
    assert!(response.json["createdAt"].is_string());
}

#[tokio::test]
async fn post_with_invalid_body_returns_400() {
    let response = post(BASE, &json!({"sku": "", "name": "", "price": -1})).await;

    assert_eq!(response.status, 400);
}

#[tokio::test]
async fn post_with_duplicate_sku_returns_409() {
    let sku = unique("DUP");
    create(product_body(&sku, "Primo", "peripherals", 10.0, 1, true)).await;

    let response = post(
        BASE,
        &product_body(&sku, "Secondo", "peripherals", 12.0, 1, true),
    )
    .await;

    assert_eq!(response.status, 409);
    assert_eq!(response.json["code"], "DUPLICATE_SKU");
}

#[tokio::test]
async fn get_by_id_returns_product() {
    let sku = unique("GET");
    let id = create(product_body(&sku, "Mouse", "peripherals", 19.90, 5, true)).await;

    let response = get(&by_id(id)).await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["id"], id);
    assert_eq!(response.json["sku"], sku.as_str());
    assert_eq!(response.json["name"], "Mouse");
}

#[tokio::test]
async fn get_by_id_missing_returns_404() {
    let response = get(&by_id(999_999_999)).await;

    assert_eq!(response.status, 404);
    assert_eq!(response.json["code"], "PRODUCT_NOT_FOUND");
    let path = response.json["path"].as_str().expect("path");
    assert!(path.ends_with("/999999999"), "{path}");
}

#[tokio::test]
async fn get_collection_applies_filters_sort_and_paging() {
    let category = unique("cat");
    for (name, price, active) in [
        ("Mouse ottico", 15.00, true),
        ("Mouse wireless", 35.00, true),
        ("Mouse vintage", 5.00, false),
        ("Monitor 27", 299.00, true),
    ] {
        create(product_body(
            &unique("S"),
            name,
            &category,
            price,
            1,
            active,
        ))
        .await;
    }

    let filtered = get_with(
        BASE,
        &[
            ("name", "mouse"),
            ("category", &category),
            ("minPrice", "10"),
            ("maxPrice", "40"),
            ("active", "true"),
            ("sort", "price"),
            ("direction", "desc"),
        ],
    )
    .await;

    assert_eq!(filtered.status, 200, "{}", filtered.text);
    assert_eq!(filtered.json["totalElements"], 2);
    assert_eq!(filtered.json["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(filtered.json["items"][0]["name"], "Mouse wireless");
    assert_eq!(filtered.json["items"][1]["name"], "Mouse ottico");

    let paged = get_with(
        BASE,
        &[
            ("category", &category),
            ("sort", "price"),
            ("page", "1"),
            ("size", "3"),
        ],
    )
    .await;

    assert_eq!(paged.status, 200);
    assert_eq!(paged.json["totalElements"], 4);
    assert_eq!(paged.json["totalPages"], 2);
    assert_eq!(paged.json["page"], 1);
    assert_eq!(paged.json["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(paged.json["items"][0]["name"], "Monitor 27");
}

#[tokio::test]
async fn get_collection_with_invalid_paging_returns_400() {
    assert_eq!(get_with(BASE, &[("size", "1000")]).await.status, 400);
    assert_eq!(get_with(BASE, &[("sort", "password")]).await.status, 400);
}

#[tokio::test]
async fn put_replaces_all_fields() {
    let id = create(product_body(
        &unique("PUT"),
        "Vecchio",
        "peripherals",
        10.0,
        1,
        true,
    ))
    .await;
    let sku = unique("PUT");

    let response = put(
        &by_id(id),
        &json!({
            "sku": sku,
            "name": "Nuovo",
            "category": "office",
            "price": 11.50,
            "stock": 9,
            "active": false,
        }),
    )
    .await;

    assert_eq!(response.status, 200, "{}", response.text);
    assert_eq!(response.json["sku"], sku.as_str());
    assert_eq!(response.json["name"], "Nuovo");
    assert!(response.json["description"].is_null());
    assert_eq!(response.json["category"], "office");
    assert_eq!(price(&response.json), Some(11.50));
    assert_eq!(response.json["stock"], 9);
    assert_eq!(response.json["active"], false);
}

#[tokio::test]
async fn put_missing_returns_404() {
    let body = product_body(&unique("PUT"), "X", "c", 1.0, 1, true);

    let response = put(&by_id(999_999_998), &body).await;

    assert_eq!(response.status, 404);
}

#[tokio::test]
async fn patch_changes_only_provided_fields() {
    let sku = unique("PATCH");
    let id = create(product_body(&sku, "Cuffie", "audio", 59.90, 4, true)).await;

    let response = patch(&by_id(id), &json!({"price": 49.90, "active": false})).await;

    assert_eq!(response.status, 200, "{}", response.text);
    assert_eq!(response.json["sku"], sku.as_str());
    assert_eq!(response.json["name"], "Cuffie");
    assert_eq!(response.json["stock"], 4);
    assert_eq!(price(&response.json), Some(49.90));
    assert_eq!(response.json["active"], false);

    // la modifica e' persistita
    let stored = get(&by_id(id)).await;
    assert_eq!(stored.status, 200);
    assert_eq!(price(&stored.json), Some(49.90));
}

#[tokio::test]
async fn patch_with_invalid_value_returns_400() {
    let id = create(product_body(
        &unique("PATCH"),
        "Cuffie",
        "audio",
        59.90,
        4,
        true,
    ))
    .await;

    let response = patch(&by_id(id), &json!({"stock": -5})).await;

    assert_eq!(response.status, 400);
}

#[tokio::test]
async fn delete_removes_product() {
    let id = create(product_body(
        &unique("DEL"),
        "Da eliminare",
        "misc",
        1.0,
        1,
        true,
    ))
    .await;

    assert_eq!(delete(&by_id(id)).await.status, 204);
    assert_eq!(get(&by_id(id)).await.status, 404);
    assert_eq!(delete(&by_id(id)).await.status, 404);
}

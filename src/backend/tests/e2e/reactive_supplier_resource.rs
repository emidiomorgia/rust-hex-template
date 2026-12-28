//! Porting di `ReactiveSupplierResourceE2ETest`: gli stessi test dello stack bloccante, piu' lo stream
//! NDJSON dal cursore e la lettura incrociata.

use serde_json::{Value, json};

use crate::support::{APP, delete, get, get_with, patch, post, put, unique};

const BASE: &str = "/api/v1/reactive/suppliers";
/// ObjectId valido ma inesistente.
const MISSING_ID: &str = "000000000000000000000000";

fn supplier_body(
    code: &str,
    name: &str,
    country: &str,
    categories: &[&str],
    active: bool,
) -> Value {
    json!({
        "code": code,
        "name": name,
        "email": format!("{}@example.com", code.to_lowercase()),
        "country": country,
        "categories": categories,
        "active": active,
    })
}

async fn create(body: Value) -> String {
    let response = post(BASE, &body).await;
    assert_eq!(response.status, 201, "{}", response.text);
    response.json["id"].as_str().expect("id").to_owned()
}

fn item(id: &str) -> String {
    format!("{BASE}/{id}")
}

#[tokio::test]
async fn post_creates_supplier_and_returns_location() {
    let code = unique("SUP");

    let body = supplier_body(
        &code,
        "Periferiche Srl",
        "it",
        &[" Audio ", "audio", "video"],
        true,
    );
    let response = post(BASE, &body).await;

    assert_eq!(response.status, 201);
    let location = response.location.expect("Location");
    assert!(location.contains(&format!("{BASE}/")), "{location}");
    let id = response.json["id"].as_str().expect("id");
    assert!(
        id.len() == 24 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{id}"
    );
    assert_eq!(response.json["code"], code);
    assert_eq!(response.json["country"], "IT");
    assert_eq!(response.json["categories"], json!(["audio", "video"]));
    assert!(!response.json["createdAt"].is_null());
}

#[tokio::test]
async fn post_with_invalid_body_returns_400() {
    let body = json!({"code": "", "name": "", "email": "non-una-mail", "country": "ITA"});

    assert_eq!(post(BASE, &body).await.status, 400);
}

#[tokio::test]
async fn post_with_duplicate_code_returns_409() {
    let code = unique("DUP");
    create(supplier_body(&code, "Primo", "IT", &[], true)).await;

    let response = post(BASE, &supplier_body(&code, "Secondo", "FR", &[], true)).await;

    assert_eq!(response.status, 409);
    assert_eq!(response.json["code"], "DUPLICATE_SUPPLIER_CODE");
}

#[tokio::test]
async fn get_by_id_returns_supplier() {
    let code = unique("GET");
    let id = create(supplier_body(
        &code,
        "Periferiche Srl",
        "IT",
        &["audio"],
        true,
    ))
    .await;

    let response = get(&item(&id)).await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["id"], id);
    assert_eq!(response.json["code"], code);
    assert_eq!(
        response.json["email"],
        format!("{}@example.com", code.to_lowercase())
    );
    assert_eq!(response.json["categories"], json!(["audio"]));
}

#[tokio::test]
async fn get_by_id_missing_returns_404() {
    let response = get(&item(MISSING_ID)).await;

    assert_eq!(response.status, 404);
    assert_eq!(response.json["code"], "SUPPLIER_NOT_FOUND");
    let path = response.json["path"].as_str().expect("path");
    assert!(path.ends_with(&format!("/{MISSING_ID}")), "{path}");
}

#[tokio::test]
async fn get_by_malformed_id_returns_404() {
    let response = get(&item("non-un-id")).await;

    assert_eq!(response.status, 404);
    assert_eq!(response.json["code"], "SUPPLIER_NOT_FOUND");
}

#[tokio::test]
async fn get_collection_applies_filters_sort_and_paging() {
    let tag = unique("tag").to_lowercase();
    for (name, country, categories, active) in [
        (
            "Periferiche Nord",
            "IT",
            vec![tag.as_str(), "peripherals"],
            true,
        ),
        ("Periferiche Sud", "IT", vec![tag.as_str()], true),
        ("Periferiche Vecchie", "IT", vec![tag.as_str()], false),
        ("Audio France", "FR", vec![tag.as_str()], true),
    ] {
        create(supplier_body(
            &unique("S"),
            name,
            country,
            &categories,
            active,
        ))
        .await;
    }

    let upper_tag = tag.to_uppercase();
    let response = get_with(
        BASE,
        &[
            ("name", "PERIFERICHE"),
            ("country", "it"),
            ("category", &upper_tag),
            ("active", "true"),
            ("sort", "name"),
            ("direction", "desc"),
        ],
    )
    .await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["totalElements"], 2);
    assert_eq!(response.json["items"].as_array().expect("items").len(), 2);
    assert_eq!(response.json["items"][0]["name"], "Periferiche Sud");
    assert_eq!(response.json["items"][1]["name"], "Periferiche Nord");

    let response = get_with(
        BASE,
        &[
            ("category", &tag),
            ("sort", "name"),
            ("page", "1"),
            ("size", "3"),
        ],
    )
    .await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["totalElements"], 4);
    assert_eq!(response.json["totalPages"], 2);
    assert_eq!(response.json["page"], 1);
    assert_eq!(response.json["items"].as_array().expect("items").len(), 1);
    assert_eq!(response.json["items"][0]["name"], "Periferiche Vecchie");
}

#[tokio::test]
async fn get_collection_with_invalid_params_returns_400() {
    for query in [("size", "1000"), ("sort", "email"), ("country", "ITA")] {
        assert_eq!(get_with(BASE, &[query]).await.status, 400, "{query:?}");
    }
}

#[tokio::test]
async fn put_replaces_all_fields() {
    let id = create(supplier_body(
        &unique("PUT"),
        "Vecchio",
        "IT",
        &["audio"],
        true,
    ))
    .await;
    let new_code = unique("PUT");

    let body = json!({
        "code": new_code,
        "name": "Nuovo",
        "email": "nuovo@example.com",
        "country": "de",
        "active": false,
    });
    let response = put(&item(&id), &body).await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["code"], new_code);
    assert_eq!(response.json["name"], "Nuovo");
    assert_eq!(response.json["email"], "nuovo@example.com");
    assert_eq!(response.json["country"], "DE");
    assert_eq!(response.json["categories"], json!([]));
    assert_eq!(response.json["active"], false);
}

#[tokio::test]
async fn put_missing_returns_404() {
    let body = supplier_body(&unique("PUT"), "X", "IT", &[], true);

    assert_eq!(put(&item(MISSING_ID), &body).await.status, 404);
}

#[tokio::test]
async fn patch_changes_only_provided_fields() {
    let code = unique("PATCH");
    let id = create(supplier_body(&code, "Cuffie Srl", "IT", &["audio"], true)).await;

    let response = patch(&item(&id), &json!({"country": "fr", "active": false})).await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["code"], code);
    assert_eq!(response.json["name"], "Cuffie Srl");
    assert_eq!(response.json["categories"], json!(["audio"]));
    assert_eq!(response.json["country"], "FR");
    assert_eq!(response.json["active"], false);

    // la modifica e' persistita
    let response = get(&item(&id)).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["country"], "FR");
}

#[tokio::test]
async fn patch_categories_replaces_the_list() {
    let body = supplier_body(
        &unique("PATCH"),
        "Cuffie Srl",
        "IT",
        &["audio", "video"],
        true,
    );
    let id = create(body).await;

    let response = patch(&item(&id), &json!({"categories": ["Office"]})).await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json["categories"], json!(["office"]));
}

#[tokio::test]
async fn patch_with_invalid_value_returns_400() {
    let id = create(supplier_body(
        &unique("PATCH"),
        "Cuffie Srl",
        "IT",
        &[],
        true,
    ))
    .await;

    let response = patch(&item(&id), &json!({"email": "non-una-mail"})).await;

    assert_eq!(response.status, 400);
}

#[tokio::test]
async fn delete_removes_supplier() {
    let id = create(supplier_body(
        &unique("DEL"),
        "Da eliminare",
        "IT",
        &[],
        true,
    ))
    .await;

    assert_eq!(delete(&item(&id)).await.status, 204);
    assert_eq!(get(&item(&id)).await.status, 404);
    assert_eq!(delete(&item(&id)).await.status, 404);
}

#[tokio::test]
async fn stream_returns_ndjson_from_the_mongodb_cursor() {
    let tag = unique("stream").to_lowercase();
    for (prefix, name, country) in [
        ("B", "Bravo", "IT"),
        ("A", "Alfa", "IT"),
        ("C", "Charlie", "FR"),
    ] {
        create(supplier_body(&unique(prefix), name, country, &[&tag], true)).await;
    }

    let response = reqwest::Client::new()
        .get(format!("{}{BASE}/stream", APP.base_url))
        .header("accept", "application/x-ndjson")
        .query(&[
            ("category", tag.as_str()),
            ("country", "IT"),
            ("sort", "name"),
            ("direction", "desc"),
        ])
        .send()
        .await
        .expect("response");

    assert_eq!(response.status(), 200);
    let content_type = response.headers()["content-type"].to_str().expect("ascii");
    assert!(
        content_type.contains("application/x-ndjson"),
        "{content_type}"
    );
    let body = response.text().await.expect("body");
    let names: Vec<String> = body
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let item: Value = serde_json::from_str(line).expect("json");
            item["name"].as_str().expect("name").to_owned()
        })
        .collect();
    assert_eq!(names, ["Bravo", "Alfa"]);
}

#[tokio::test]
async fn same_collection_as_the_blocking_stack() {
    let code = unique("CROSS");
    let body = supplier_body(&code, "Creato dal bloccante", "IT", &["cross"], true);
    let response = post("/api/v1/suppliers", &body).await;
    assert_eq!(response.status, 201);
    let id = response.json["id"].as_str().expect("id").to_owned();

    let response = get(&item(&id)).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.json["code"], code);

    assert_eq!(delete(&item(&id)).await.status, 204);
    let blocking = get(&format!("/api/v1/suppliers/{id}")).await;
    assert_eq!(blocking.status, 404);
}

//! Porting di `CategoryInsightsResourceE2ETest` e `ReactiveCategoryInsightsResourceE2ETest`: stessi scenari e stesse
//! risposte per i due stack. Ogni test usa una categoria univoca, quindi le statistiche contano solo i propri prodotti.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::support::{TestResponse, get, get_with, post, unique};

async fn create_product(path: &str, category: &str, price: f64, stock: i32, active: bool) {
    let body = json!({
        "sku": unique("SKU"), "name": "Prodotto", "category": category,
        "price": price, "stock": stock, "active": active,
    });
    assert_eq!(post(path, &body).await.status, StatusCode::CREATED);
}

async fn insights(base: &str, category: &str, simulations: &str) -> TestResponse {
    let path = format!("{base}/{category}");
    get_with(&path, &[("simulations", simulations)]).await
}

macro_rules! scenarios {
    ($stack:ident, $base:literal, $products:literal) => {
        mod $stack {
            use super::*;

            #[tokio::test]
            async fn returns_statistics_and_simulation_for_the_category() {
                let category = unique("insights");
                create_product($products, &category, 10.00, 5, true).await;
                create_product($products, &category, 30.00, 3, false).await;

                let response = insights($base, &category, "20000").await;
                assert_eq!(response.status, StatusCode::OK);
                let json = response.json;
                assert_eq!(json["category"], category);
                assert_eq!(json["statistics"]["productCount"], 2);
                assert_eq!(json["statistics"]["activeCount"], 1);
                assert_eq!(json["statistics"]["averagePrice"].as_f64(), Some(20.0));
                assert_eq!(json["statistics"]["minPrice"].as_f64(), Some(10.0));
                assert_eq!(json["statistics"]["maxPrice"].as_f64(), Some(30.0));
                assert_eq!(json["statistics"]["totalStock"], 8);
                let simulation = &json["demandSimulation"];
                assert_eq!(simulation["iterations"], 20_000);
                assert!(simulation["expectedDailyDemand"].as_f64().unwrap() > 0.0);
                assert!(simulation["stockoutProbability"].is_number());
                assert!(json["timings"]["totalMillis"].as_i64().unwrap() >= 0);
            }

            #[tokio::test]
            async fn category_is_case_insensitive_and_trimmed() {
                let category = unique("case");
                create_product($products, &category, 5.00, 1, true).await;
                let padded = format!("%20{}%20", category.to_uppercase());
                let response = insights($base, &padded, "1000").await;
                assert_eq!(response.status, StatusCode::OK);
                assert_eq!(response.json["statistics"]["productCount"], 1);
            }

            #[tokio::test]
            async fn empty_category_returns_zero_counts_and_null_prices() {
                let response = insights($base, &unique("vuota"), "1000").await;
                assert_eq!(response.status, StatusCode::OK);
                let statistics = &response.json["statistics"];
                assert_eq!(statistics["productCount"], 0);
                assert_eq!(statistics.get("averagePrice"), Some(&Value::Null));
                assert_eq!(response.json["demandSimulation"]["iterations"], 1_000);
            }

            #[tokio::test]
            async fn uses_default_simulations_when_not_given() {
                let response = get(&format!("{}/{}", $base, unique("default"))).await;
                assert_eq!(response.status, StatusCode::OK);
                assert_eq!(response.json["demandSimulation"]["iterations"], 1_000_000);
            }

            #[tokio::test]
            async fn rejects_simulations_out_of_range() {
                for simulations in ["10", "20000000"] {
                    let response = insights($base, "peripherals", simulations).await;
                    assert_eq!(response.status, StatusCode::BAD_REQUEST);
                }
            }
        }
    };
}

scenarios!(blocking, "/api/v1/category-insights", "/api/v1/products");
scenarios!(
    reactive,
    "/api/v1/reactive/category-insights",
    "/api/v1/reactive/products"
);

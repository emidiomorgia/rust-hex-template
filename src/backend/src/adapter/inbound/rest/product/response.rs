use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::adapter::decimal;

/// Rappresentazione REST di un prodotto
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProductResponse {
    #[schema(example = 42)]
    pub id: i64,
    #[schema(example = "SKU-0001")]
    pub sku: String,
    #[schema(example = "Tastiera meccanica")]
    pub name: String,
    #[schema(example = "Layout ITA, switch rossi")]
    pub description: Option<String>,
    #[schema(example = "peripherals")]
    pub category: String,
    #[serde(with = "decimal")]
    #[schema(value_type = f64, example = 89.90)]
    pub price: BigDecimal,
    #[schema(example = 25)]
    pub stock: i32,
    #[schema(example = true)]
    pub active: bool,
    #[schema(example = "2026-12-19T10:15:30Z")]
    pub created_at: DateTime<Utc>,
    #[schema(example = "2026-12-19T10:15:30Z")]
    pub updated_at: DateTime<Utc>,
}

/// Solo schema OpenAPI: il corpo della ricerca e' un `PagedResponse<ProductResponse>`.
#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProductPageResponse {
    pub items: Vec<ProductResponse>,
    pub page: i32,
    pub size: i32,
    pub total_elements: i64,
    pub total_pages: i32,
}

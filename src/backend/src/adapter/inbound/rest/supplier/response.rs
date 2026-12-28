use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

/// Rappresentazione REST di un fornitore
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SupplierResponse {
    #[schema(example = "6763f0c2a1b2c3d4e5f60718")]
    pub id: String,
    #[schema(example = "SUP-0001")]
    pub code: String,
    #[schema(example = "Periferiche Srl")]
    pub name: String,
    #[schema(example = "ordini@periferiche.it")]
    pub email: String,
    #[schema(example = "IT")]
    pub country: String,
    #[schema(example = json!(["peripherals", "audio"]))]
    pub categories: Vec<String>,
    #[schema(example = true)]
    pub active: bool,
    #[schema(example = "2026-12-19T10:15:30Z")]
    pub created_at: DateTime<Utc>,
    #[schema(example = "2026-12-19T10:15:30Z")]
    pub updated_at: DateTime<Utc>,
}

/// Solo per documentare in OpenAPI la risposta paginata, che a runtime e' `PagedResponse`.
#[derive(Debug, ToSchema)]
#[schema(rename_all = "camelCase")]
pub struct SupplierPageResponse {
    pub items: Vec<SupplierResponse>,
    pub page: i32,
    pub size: i32,
    pub total_elements: i64,
    pub total_pages: i32,
}

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Prenotazione di stock
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReservationResponse {
    pub id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub customer_code: String,
    pub quantity: i32,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Giacenza di uno SKU
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StockItemResponse {
    pub sku: String,
    pub product_name: String,
    /// Giacenza fisica
    pub on_hand: i32,
    /// Quantita' impegnata dalle prenotazioni
    pub allocated: i32,
    /// onHand - allocated
    pub available: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Solo per OpenAPI: da' un nome stabile alla pagina di prenotazioni.
#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReservationPageResponse {
    pub items: Vec<ReservationResponse>,
    pub page: i32,
    pub size: i32,
    pub total_elements: i64,
    pub total_pages: i32,
}

/// Solo per OpenAPI: da' un nome stabile alla pagina di giacenze.
#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StockItemPageResponse {
    pub items: Vec<StockItemResponse>,
    pub page: i32,
    pub size: i32,
    pub total_elements: i64,
    pub total_pages: i32,
}

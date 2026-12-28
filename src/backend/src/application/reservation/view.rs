use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Proiezione di lettura di una prenotazione, con il nome del prodotto.
#[derive(Debug, Clone, PartialEq)]
pub struct ReservationView {
    pub id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub customer_code: String,
    pub quantity: i32,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Proiezione di lettura di una giacenza.
#[derive(Debug, Clone, PartialEq)]
pub struct StockItemView {
    pub sku: String,
    pub product_name: String,
    pub on_hand: i32,
    pub allocated: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl StockItemView {
    pub fn available(&self) -> i32 {
        self.on_hand - self.allocated
    }
}

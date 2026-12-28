use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};

/// Prodotto restituito dai casi d'uso.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductResult {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

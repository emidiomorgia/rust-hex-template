use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};

/// Modello del core applicativo.
///
/// Livello 1 (no DDD): dati senza comportamento di dominio. Non dipende dalla persistenza: la
/// mappatura verso la tabella avviene nell'adapter.
#[derive(Debug, Clone)]
pub struct Product {
    /// `None` = non ancora persistito.
    pub id: Option<i64>,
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

/// Identita' basata sull'id: due prodotti non ancora persistiti non sono uguali.
impl PartialEq for Product {
    fn eq(&self, other: &Self) -> bool {
        self.id.is_some() && self.id == other.id
    }
}

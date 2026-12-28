use bigdecimal::BigDecimal;
use uuid::Uuid;

/// Creazione di un prodotto.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateProductCommand {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
}

/// Sostituzione completa (PUT).
#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceProductCommand {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
}

/// Aggiornamento parziale (PATCH): i campi `None` non cambiano.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchProductCommand {
    pub id: i64,
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub price: Option<BigDecimal>,
    pub stock: Option<i32>,
    pub active: Option<bool>,
}

/// Cancellazione di un prodotto.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteProductCommand {
    pub id: i64,
}

/// Creazione da un integration event di un altro microservizio.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportProductCommand {
    pub source_event_id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
}

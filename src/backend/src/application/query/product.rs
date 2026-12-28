use bigdecimal::BigDecimal;

use crate::application::pagination::SortDirection;

/// Dettaglio di un prodotto.
#[derive(Debug, Clone, PartialEq)]
pub struct GetProductByIdQuery {
    pub id: i64,
}

/// Ricerca paginata con filtri opzionali.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchProductsQuery {
    pub name: Option<String>,
    pub category: Option<String>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub active: Option<bool>,
    pub page: i32,
    pub size: i32,
    pub sort_by: Option<String>,
    pub direction: SortDirection,
}

use bigdecimal::BigDecimal;

use crate::domain::exception::DomainError;

/// Aggregati dei prodotti di una categoria; prezzi `None` se la categoria e' vuota.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CategoryStatistics {
    pub product_count: i64,
    pub active_count: i64,
    pub average_price: Option<BigDecimal>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub total_stock: i64,
}

impl CategoryStatistics {
    pub fn empty() -> Self {
        Self::default()
    }
}

/// Port di uscita in sola lettura. Il confronto della categoria non distingue maiuscole e minuscole.
pub trait CategoryStatisticsReader: Send + Sync {
    fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError>;
}

use bigdecimal::BigDecimal;

use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::outbound::TransactionSynchronizations;
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

/// Filtri di ricerca, in AND; `None` = nessun filtro.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProductSearchCriteria {
    pub name: Option<String>,
    pub category: Option<String>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub active: Option<bool>,
}

/// Port di uscita (driven port) verso la persistenza dei prodotti.
pub trait ProductRepository: Send + Sync {
    fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError>;
    fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError>;
    fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError>;
    /// Inserisce se `id` e' `None`, altrimenti aggiorna. Restituisce lo stato persistito.
    fn save(&self, product: &Product) -> Result<Product, DomainError>;
    /// `true` se il record esisteva ed e' stato cancellato.
    fn delete_by_id(&self, id: i64) -> Result<bool, DomainError>;
}

/// Transazione aperta: equivalente esplicito di un metodo `@Transactional`.
/// Se viene rilasciata senza `commit`, la transazione e' annullata.
pub trait ProductUnitOfWork: Send {
    /// Repository che lavora dentro questa transazione.
    fn products(&self) -> &dyn ProductRepository;
    fn synchronizations(&self) -> &dyn TransactionSynchronizations;
    fn commit(self: Box<Self>) -> Result<(), DomainError>;
}

pub trait ProductTransactions: Send + Sync {
    fn begin(&self) -> Result<Box<dyn ProductUnitOfWork>, DomainError>;
}

use async_trait::async_trait;
use futures::stream::BoxStream;

use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::ProductSearchCriteria;
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

/// Versione reattiva di `ProductRepository`: stesso contratto, risultati asincroni.
#[async_trait]
pub trait ReactiveProductRepository: Send + Sync {
    async fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError>;
    /// Nulla viene eseguito finche' lo stream non viene consumato.
    fn stream(
        &self,
        criteria: ProductSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Product, DomainError>>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError>;
    async fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError>;
    async fn save(&self, product: &Product) -> Result<Product, DomainError>;
    async fn delete_by_id(&self, id: i64) -> Result<bool, DomainError>;
}

/// Transazione reattiva aperta. Se viene rilasciata senza `commit`, e' annullata.
#[async_trait]
pub trait ReactiveProductUnitOfWork: Send + Sync {
    fn products(&self) -> &dyn ReactiveProductRepository;
    /// Quando la future si completa la transazione e' confermata: gli integration event si pubblicano dopo.
    async fn commit(self: Box<Self>) -> Result<(), DomainError>;
}

/// Confine transazionale reattivo: equivalente della port `ReactiveTransactions`.
#[async_trait]
pub trait ReactiveProductTransactions: Send + Sync {
    async fn begin(&self) -> Result<Box<dyn ReactiveProductUnitOfWork>, DomainError>;
}

/// Il chiamante la invoca dopo il commit; la future si completa quando il broker ha confermato.
/// Un invio fallito viene solo registrato nel log.
#[async_trait]
pub trait ReactiveProductEventPublisher: Send + Sync {
    async fn publish_created(&self, product: &Product);
}

use async_trait::async_trait;
use futures::stream::BoxStream;

use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::SupplierSearchCriteria;
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

/// Versione reattiva di `SupplierRepository`: stesso contratto, risultati asincroni.
#[async_trait]
pub trait ReactiveSupplierRepository: Send + Sync {
    async fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError>;
    /// Nulla viene eseguito finche' lo stream non viene consumato.
    fn stream(
        &self,
        criteria: SupplierSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Supplier, DomainError>>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError>;
    async fn exists_by_code(&self, code: &str) -> Result<bool, DomainError>;
    async fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError>;
    async fn delete_by_id(&self, id: &str) -> Result<bool, DomainError>;
}

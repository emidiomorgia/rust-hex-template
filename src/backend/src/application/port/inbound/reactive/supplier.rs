use async_trait::async_trait;
use futures::stream::BoxStream;

use crate::application::command::supplier::{
    CreateSupplierCommand, DeleteSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::application::pagination::PageResult;
use crate::application::query::supplier::{GetSupplierByIdQuery, SearchSuppliersQuery};
use crate::domain::exception::DomainError;

/// Versione reattiva di `SupplierUseCase`.
#[async_trait]
pub trait ReactiveSupplierUseCase: Send + Sync {
    async fn search(
        &self,
        query: SearchSuppliersQuery,
    ) -> Result<PageResult<SupplierResult>, DomainError>;
    /// Flusso di tutti gli elementi che soddisfano i filtri, nell'ordine richiesto; la paginazione e' ignorata.
    fn stream(
        &self,
        query: SearchSuppliersQuery,
    ) -> BoxStream<'static, Result<SupplierResult, DomainError>>;
    async fn get_by_id(&self, query: GetSupplierByIdQuery) -> Result<SupplierResult, DomainError>;
    async fn create(&self, command: CreateSupplierCommand) -> Result<SupplierResult, DomainError>;
    async fn replace(&self, command: ReplaceSupplierCommand)
    -> Result<SupplierResult, DomainError>;
    async fn patch(&self, command: PatchSupplierCommand) -> Result<SupplierResult, DomainError>;
    async fn delete(&self, command: DeleteSupplierCommand) -> Result<(), DomainError>;
}

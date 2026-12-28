use async_trait::async_trait;
use futures::stream::BoxStream;

use crate::application::command::product::{
    CreateProductCommand, DeleteProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::application::pagination::PageResult;
use crate::application::query::product::{GetProductByIdQuery, SearchProductsQuery};
use crate::domain::exception::DomainError;

/// Versione reattiva di `ProductUseCase`: stessi command, query e result, ma ogni operazione e' una future.
#[async_trait]
pub trait ReactiveProductUseCase: Send + Sync {
    async fn search(
        &self,
        query: SearchProductsQuery,
    ) -> Result<PageResult<ProductResult>, DomainError>;
    /// Flusso di tutti gli elementi che soddisfano i filtri, nell'ordine richiesto; la paginazione e' ignorata.
    fn stream(
        &self,
        query: SearchProductsQuery,
    ) -> BoxStream<'static, Result<ProductResult, DomainError>>;
    async fn get_by_id(&self, query: GetProductByIdQuery) -> Result<ProductResult, DomainError>;
    async fn create(&self, command: CreateProductCommand) -> Result<ProductResult, DomainError>;
    async fn replace(&self, command: ReplaceProductCommand) -> Result<ProductResult, DomainError>;
    async fn patch(&self, command: PatchProductCommand) -> Result<ProductResult, DomainError>;
    async fn delete(&self, command: DeleteProductCommand) -> Result<(), DomainError>;
}

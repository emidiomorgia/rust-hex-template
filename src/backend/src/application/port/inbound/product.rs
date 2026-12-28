use crate::application::command::product::{
    CreateProductCommand, DeleteProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::application::pagination::PageResult;
use crate::application::query::product::{GetProductByIdQuery, SearchProductsQuery};
use crate::domain::exception::DomainError;

/// Port di ingresso (driving port) dei prodotti, versione bloccante.
pub trait ProductUseCase: Send + Sync {
    fn search(&self, query: SearchProductsQuery) -> Result<PageResult<ProductResult>, DomainError>;
    fn get_by_id(&self, query: GetProductByIdQuery) -> Result<ProductResult, DomainError>;
    fn create(&self, command: CreateProductCommand) -> Result<ProductResult, DomainError>;
    fn replace(&self, command: ReplaceProductCommand) -> Result<ProductResult, DomainError>;
    fn patch(&self, command: PatchProductCommand) -> Result<ProductResult, DomainError>;
    fn delete(&self, command: DeleteProductCommand) -> Result<(), DomainError>;
}

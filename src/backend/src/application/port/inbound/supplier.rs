use crate::application::command::supplier::{
    CreateSupplierCommand, DeleteSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::application::pagination::PageResult;
use crate::application::query::supplier::{GetSupplierByIdQuery, SearchSuppliersQuery};
use crate::domain::exception::DomainError;

/// Port di ingresso (driving port) dei fornitori: che stiano su un altro store non e' visibile da qui.
pub trait SupplierUseCase: Send + Sync {
    fn search(
        &self,
        query: SearchSuppliersQuery,
    ) -> Result<PageResult<SupplierResult>, DomainError>;
    fn get_by_id(&self, query: GetSupplierByIdQuery) -> Result<SupplierResult, DomainError>;
    fn create(&self, command: CreateSupplierCommand) -> Result<SupplierResult, DomainError>;
    fn replace(&self, command: ReplaceSupplierCommand) -> Result<SupplierResult, DomainError>;
    fn patch(&self, command: PatchSupplierCommand) -> Result<SupplierResult, DomainError>;
    fn delete(&self, command: DeleteSupplierCommand) -> Result<(), DomainError>;
}

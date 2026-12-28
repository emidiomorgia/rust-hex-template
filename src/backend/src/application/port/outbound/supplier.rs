use crate::application::pagination::{PageRequest, PageResult};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

/// Filtri di ricerca, in AND; `None` = nessun filtro.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SupplierSearchCriteria {
    pub name: Option<String>,
    pub country: Option<String>,
    pub category: Option<String>,
    pub active: Option<bool>,
}

/// Port di uscita (driven port) verso la persistenza dei fornitori.
///
/// Nessuna transazione: ogni caso d'uso scrive un solo elemento.
pub trait SupplierRepository: Send + Sync {
    fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError>;
    /// Un id inesistente o non valido per lo store restituisce `None`.
    fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError>;
    fn exists_by_code(&self, code: &str) -> Result<bool, DomainError>;
    /// Inserisce se `id` e' `None`, altrimenti aggiorna. Codice duplicato: `DuplicateSupplierCode`.
    fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError>;
    /// `true` se l'elemento esisteva ed e' stato cancellato.
    fn delete_by_id(&self, id: &str) -> Result<bool, DomainError>;
}

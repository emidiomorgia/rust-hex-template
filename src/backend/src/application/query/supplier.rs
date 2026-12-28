use crate::application::pagination::SortDirection;

/// Dettaglio di un fornitore.
#[derive(Debug, Clone, PartialEq)]
pub struct GetSupplierByIdQuery {
    pub id: String,
}

/// Ricerca paginata con filtri opzionali.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchSuppliersQuery {
    pub name: Option<String>,
    pub country: Option<String>,
    pub category: Option<String>,
    pub active: Option<bool>,
    pub page: i32,
    pub size: i32,
    pub sort_by: Option<String>,
    pub direction: SortDirection,
}

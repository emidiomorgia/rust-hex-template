/// Creazione di un fornitore.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateSupplierCommand {
    pub code: String,
    pub name: String,
    pub email: String,
    pub country: String,
    pub categories: Vec<String>,
    pub active: bool,
}

/// Sostituzione completa (PUT).
#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceSupplierCommand {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: String,
    pub country: String,
    pub categories: Vec<String>,
    pub active: bool,
}

/// Aggiornamento parziale (PATCH): i campi `None` non cambiano.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchSupplierCommand {
    pub id: String,
    pub code: Option<String>,
    pub name: Option<String>,
    pub email: Option<String>,
    pub country: Option<String>,
    pub categories: Option<Vec<String>>,
    pub active: Option<bool>,
}

/// Cancellazione di un fornitore.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteSupplierCommand {
    pub id: String,
}

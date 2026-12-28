use chrono::{DateTime, Utc};

/// Fornitore restituito dai casi d'uso.
#[derive(Debug, Clone, PartialEq)]
pub struct SupplierResult {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: String,
    pub country: String,
    pub categories: Vec<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

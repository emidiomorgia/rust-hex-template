use chrono::{DateTime, Utc};

/// Modello del core applicativo per i fornitori (livello 1, nessun comportamento).
#[derive(Debug, Clone)]
pub struct Supplier {
    /// Identificativo opaco assegnato dallo store; `None` = non ancora persistito.
    pub id: Option<String>,
    pub code: String,
    pub name: String,
    pub email: String,
    pub country: String,
    pub categories: Vec<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Identita' basata sull'id: due fornitori non ancora persistiti non sono uguali.
impl PartialEq for Supplier {
    fn eq(&self, other: &Self) -> bool {
        self.id.is_some() && self.id == other.id
    }
}

use std::any::Any;

use thiserror::Error;
use uuid::Uuid;

use crate::adapter::validation::Violation;
use crate::domain::exception::DomainError;

/// Perche' un messaggio non e' stato gestito: finisce negli header della DLQ.
#[derive(Debug, Error)]
pub enum ConsumeError {
    #[error("Messaggio vuoto o non deserializzabile")]
    Unreadable(#[source] Option<serde_json::Error>),
    #[error("Messaggio {} non valido", event_id.map_or("null".to_owned(), |id| id.to_string()))]
    Invalid {
        event_id: Option<Uuid>,
        violations: Vec<Violation>,
    },
    #[error(transparent)]
    Handler(#[from] DomainError),
    #[error("Handler terminato con un panic: {0}")]
    Panic(String),
}

impl ConsumeError {
    pub fn from_panic(panic: Box<dyn Any + Send>) -> Self {
        let text = panic
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| panic.downcast_ref::<String>().cloned());
        Self::Panic(text.unwrap_or_else(|| "causa sconosciuta".into()))
    }

    /// Tipo stabile dell'errore: sostituisce il nome della classe dell'eccezione Java.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unreadable(_) => "UNREADABLE_MESSAGE",
            Self::Invalid { .. } => "CONSTRAINT_VIOLATION",
            Self::Handler(error) => error.code(),
            Self::Panic(_) => "PANIC",
        }
    }

    /// Tipo e descrizione della causa, se c'e'.
    pub fn cause(&self) -> Option<(&'static str, String)> {
        match self {
            Self::Unreadable(Some(error)) => Some(("INVALID_JSON", error.to_string())),
            Self::Handler(DomainError::Infrastructure(source)) => {
                Some(("INFRASTRUCTURE", source.to_string()))
            }
            _ => None,
        }
    }
}

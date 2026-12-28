//! Normalizzazione dei valori in ingresso, condivisa dai mapper REST e Kafka.

use crate::domain::exception::DomainError;

/// Come `String.trim()`: toglie spazi e caratteri di controllo ASCII.
pub fn trim(value: &str) -> String {
    value.trim_matches(|c| c <= ' ').to_owned()
}

/// Un testo vuoto o di soli spazi vale come assente.
pub fn blank_to_none(value: Option<&str>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty()).map(trim)
}

/// Campo obbligatorio di una request gia' validata: se manca, il chiamante ha saltato la validazione.
pub fn required<T>(value: Option<T>, field: &str) -> Result<T, DomainError> {
    value.ok_or_else(|| DomainError::InvalidArgument(format!("{field} must not be null")))
}

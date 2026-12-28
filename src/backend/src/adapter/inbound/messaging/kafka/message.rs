use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::error::ConsumeError;
use crate::adapter::decimal;
use crate::adapter::validation::{Validate, Validator};

pub const PRODUCT_IMPORTED: &str = "ProductImported";

/// Contratto dell'evento in ingresso `ProductImported`.
///
/// Appartiene all'adapter: e' il formato concordato con il microservizio produttore, non un tipo del core. I campi
/// obbligatori sono `Option`, cosi' le violazioni emergono tutte insieme.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductImportedMessage {
    pub event_id: Option<Uuid>,
    pub event_type: Option<String>,
    pub occurred_at: Option<DateTime<Utc>>,
    pub data: Option<ProductImportedData>,
}

/// Stessi vincoli di `CreateProductRequest`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductImportedData {
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(default, with = "decimal::option")]
    pub price: Option<BigDecimal>,
    pub stock: Option<i32>,
    pub active: Option<bool>,
}

impl ProductImportedMessage {
    /// `None` per un record senza valore o con JSON `null`.
    pub fn from_payload(payload: Option<&[u8]>) -> Result<Option<Self>, ConsumeError> {
        match payload {
            None => Ok(None),
            Some(bytes) => {
                serde_json::from_slice(bytes).map_err(|e| ConsumeError::Unreadable(Some(e)))
            }
        }
    }

    /// Controlli comuni ai due stack. Restituisce `None` se il tipo di evento non e' gestito (es. nuova versione
    /// del produttore): si ignora, senza mandarlo in DLQ.
    pub fn accept(message: Option<Self>) -> Result<Option<Self>, ConsumeError> {
        let message = message.ok_or(ConsumeError::Unreadable(None))?;
        let violations = message.violations("");
        if !violations.is_empty() {
            return Err(ConsumeError::Invalid {
                event_id: message.event_id,
                violations,
            });
        }
        if message.event_type.as_deref() != Some(PRODUCT_IMPORTED) {
            tracing::warn!(
                event_id = ?message.event_id,
                event_type = message.event_type,
                "Evento ignorato: tipo non gestito"
            );
            return Ok(None);
        }
        Ok(Some(message))
    }
}

impl Validate for ProductImportedMessage {
    fn validate(&self, v: &mut Validator) {
        v.not_null("eventId", &self.event_id)
            .not_blank("eventType", self.event_type.as_deref())
            .not_null("data", &self.data);
        if let Some(data) = &self.data {
            v.not_blank("data.sku", data.sku.as_deref())
                .size("data.sku", data.sku.as_deref(), 0, 64)
                .code("data.sku", data.sku.as_deref())
                .not_blank("data.name", data.name.as_deref())
                .size("data.name", data.name.as_deref(), 0, 200)
                .size("data.description", data.description.as_deref(), 0, 2000)
                .not_blank("data.category", data.category.as_deref())
                .size("data.category", data.category.as_deref(), 0, 100)
                .not_null("data.price", &data.price)
                .decimal_not_negative("data.price", data.price.as_ref())
                .digits("data.price", data.price.as_ref(), 10, 2)
                .not_null("data.stock", &data.stock)
                .positive_or_zero("data.stock", data.stock.map(i64::from))
                .not_null("data.active", &data.active);
        }
    }
}

/// Messaggio di prova condiviso dai test dei due consumer.
#[cfg(test)]
pub fn sample(event_type: &str, sku: &str, price: &str) -> ProductImportedMessage {
    ProductImportedMessage {
        event_id: Some(Uuid::new_v4()),
        event_type: Some(event_type.into()),
        occurred_at: Some(Utc::now()),
        data: Some(ProductImportedData {
            sku: Some(sku.into()),
            name: Some("Mouse".into()),
            description: None,
            category: Some("peripherals".into()),
            price: Some(price.parse().unwrap()),
            stock: Some(1),
            active: Some(true),
        }),
    }
}

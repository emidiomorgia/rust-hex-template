//! Messaggio -> command (`ProductMessageMapper`), con le stesse normalizzazioni dell'adapter REST.

use super::message::ProductImportedMessage;
use crate::adapter::text::{required, trim};
use crate::application::command::product::ImportProductCommand;
use crate::domain::exception::DomainError;

/// Il messaggio deve essere gia' validato: un campo obbligatorio assente e' comunque rifiutato.
pub fn to_command(message: ProductImportedMessage) -> Result<ImportProductCommand, DomainError> {
    let data = required(message.data, "data")?;
    Ok(ImportProductCommand {
        source_event_id: required(message.event_id, "eventId")?,
        sku: trim(&required(data.sku, "data.sku")?),
        name: trim(&required(data.name, "data.name")?),
        description: data.description,
        category: trim(&required(data.category, "data.category")?),
        price: required(data.price, "data.price")?,
        stock: required(data.stock, "data.stock")?,
        active: required(data.active, "data.active")?,
    })
}

/// Porting di `ProductMessageMapperTest`.
#[cfg(test)]
mod tests {
    use chrono::Utc;
    use uuid::Uuid;

    use super::super::message::{PRODUCT_IMPORTED, ProductImportedData};
    use super::*;

    #[test]
    fn maps_message_to_command_and_trims_text_fields() {
        let event_id = Uuid::new_v4();
        let message = ProductImportedMessage {
            event_id: Some(event_id),
            event_type: Some(PRODUCT_IMPORTED.into()),
            occurred_at: Some(Utc::now()),
            data: Some(ProductImportedData {
                sku: Some(" SKU-1 ".into()),
                name: Some(" Mouse ".into()),
                description: Some("desc".into()),
                category: Some(" peripherals ".into()),
                price: Some("19.90".parse().unwrap()),
                stock: Some(3),
                active: Some(false),
            }),
        };

        let command = to_command(message).unwrap();

        assert_eq!(command.source_event_id, event_id);
        assert_eq!(command.sku, "SKU-1");
        assert_eq!(command.name, "Mouse");
        assert_eq!(command.description.as_deref(), Some("desc"));
        assert_eq!(command.category, "peripherals");
        // `BigDecimal.equals` confronta anche la scala
        assert_eq!(command.price.to_plain_string(), "19.90");
        assert_eq!(command.stock, 3);
        assert!(!command.active);
    }
}

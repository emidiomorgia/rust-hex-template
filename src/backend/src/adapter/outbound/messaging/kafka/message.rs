use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::emitter::IntegrationEventMessage;
use crate::adapter::decimal;
use crate::domain::model::Product;

pub const PRODUCT_CREATED: &str = "ProductCreated";

/// Contratto dell'evento `ProductCreated` (chiave = SKU).
///
/// E' il formato pubblico verso gli altri microservizi: cambia solo in modo retrocompatibile, altrimenti si crea
/// un nuovo topic versionato. Per questo non coincide con `Product`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCreatedData {
    pub id: Option<i64>,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    #[serde(with = "decimal")]
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
}

pub type ProductCreatedMessage = IntegrationEventMessage<ProductCreatedData>;

/// `ProductCreatedMessageMapper`: id e istante dell'evento sono decisi dall'adapter.
pub fn to_message(
    product: &Product,
    event_id: Uuid,
    occurred_at: DateTime<Utc>,
) -> ProductCreatedMessage {
    IntegrationEventMessage {
        event_id,
        event_type: PRODUCT_CREATED,
        occurred_at,
        data: ProductCreatedData {
            id: product.id,
            sku: product.sku.clone(),
            name: product.name.clone(),
            description: product.description.clone(),
            category: product.category.clone(),
            price: product.price.clone(),
            stock: product.stock,
            active: product.active,
            created_at: product.created_at,
        },
    }
}

/// Porting di `ProductCreatedMessageMapperTest`.
#[cfg(test)]
mod tests {
    use super::*;

    fn instant(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn product(created: DateTime<Utc>) -> Product {
        Product {
            id: Some(5),
            sku: "SKU-1".into(),
            name: "Mouse".into(),
            description: Some("desc".into()),
            category: "peripherals".into(),
            price: "19.90".parse().unwrap(),
            stock: 3,
            active: true,
            created_at: created,
            updated_at: created,
        }
    }

    #[test]
    fn maps_product_to_message_with_given_event_id_and_instant() {
        let created = instant("2026-01-01T10:00:00Z");
        let occurred = instant("2026-01-01T10:00:01Z");
        let event_id = Uuid::new_v4();

        let message = to_message(&product(created), event_id, occurred);

        assert_eq!(message.event_id, event_id);
        assert_eq!(message.event_type, "ProductCreated");
        assert_eq!(message.occurred_at, occurred);
        assert_eq!(message.data.id, Some(5));
        assert_eq!(message.data.sku, "SKU-1");
        assert_eq!(message.data.name, "Mouse");
        assert_eq!(message.data.description.as_deref(), Some("desc"));
        assert_eq!(message.data.category, "peripherals");
        // `BigDecimal.equals` confronta anche la scala
        assert_eq!(message.data.price.to_plain_string(), "19.90");
        assert_eq!(message.data.stock, 3);
        assert!(message.data.active);
        assert_eq!(message.data.created_at, created);
    }

    #[test]
    fn json_format_is_the_public_contract() {
        let mut product = product(instant("2026-01-01T10:00:00Z"));
        product.description = None;
        let message = to_message(&product, Uuid::nil(), instant("2026-01-01T10:00:01Z"));

        assert_eq!(
            serde_json::to_string(&message).unwrap(),
            concat!(
                r#"{"eventId":"00000000-0000-0000-0000-000000000000","eventType":"ProductCreated","#,
                r#""occurredAt":"2026-01-01T10:00:01Z","data":{"id":5,"sku":"SKU-1","name":"Mouse","#,
                r#""description":null,"category":"peripherals","price":19.90,"stock":3,"active":true,"#,
                r#""createdAt":"2026-01-01T10:00:00Z"}}"#
            )
        );
    }
}

//! Riga della tabella `product` e conversioni (`ProductEntity`, `ProductEntityMapper`).

use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use diesel::prelude::*;

use crate::adapter::outbound::persistence::postgres::diesel::schema::product;
use crate::domain::model::Product;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = product)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub(super) struct ProductRow {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub price: BigDecimal,
    pub stock: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Colonne scritte sia dall'insert sia dall'update: `id` e `created_at` non sono tra queste.
#[derive(Debug, Insertable, AsChangeset)]
#[diesel(table_name = product, treat_none_as_null = true)]
pub(super) struct ProductValues<'a> {
    pub sku: &'a str,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub category: &'a str,
    pub price: &'a BigDecimal,
    pub stock: i32,
    pub active: bool,
    pub updated_at: DateTime<Utc>,
}

impl<'a> From<&'a Product> for ProductValues<'a> {
    fn from(product: &'a Product) -> Self {
        Self {
            sku: &product.sku,
            name: &product.name,
            description: product.description.as_deref(),
            category: &product.category,
            price: &product.price,
            stock: product.stock,
            active: product.active,
            updated_at: product.updated_at,
        }
    }
}

impl From<ProductRow> for Product {
    fn from(row: ProductRow) -> Self {
        Self {
            id: Some(row.id),
            sku: row.sku,
            name: row.name,
            description: row.description,
            category: row.category,
            price: row.price,
            stock: row.stock,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use diesel::pg::Pg;

    use super::*;

    fn instant(value: &str) -> DateTime<Utc> {
        value.parse().unwrap()
    }

    #[test]
    fn copy_to_new_entity_and_back() {
        let created = instant("2026-01-01T00:00:00Z");
        let product = Product {
            id: None,
            sku: "SKU-1".into(),
            name: "Mouse".into(),
            description: Some("d".into()),
            category: "peripherals".into(),
            price: "19.90".parse().unwrap(),
            stock: 7,
            active: true,
            created_at: created,
            updated_at: created,
        };
        let values = ProductValues::from(&product);
        // Simula la riga restituita dal database, con l'id generato
        let row = ProductRow {
            id: 10,
            sku: values.sku.into(),
            name: values.name.into(),
            description: values.description.map(Into::into),
            category: values.category.into(),
            price: values.price.clone(),
            stock: values.stock,
            active: values.active,
            created_at: product.created_at,
            updated_at: values.updated_at,
        };

        let back = Product::from(row);

        assert_eq!(back.id, Some(10));
        assert_eq!(back.sku, "SKU-1");
        assert_eq!(back.price.to_plain_string(), "19.90");
        assert_eq!(back.stock, 7);
        assert_eq!(back.created_at, created);
    }

    #[test]
    fn copy_to_existing_entity_preserves_id_and_created_at() {
        let updated = instant("2026-02-01T00:00:00Z");
        let product = Product {
            id: Some(3),
            sku: "SKU-2".into(),
            name: "Tastiera".into(),
            description: None,
            category: "peripherals".into(),
            price: "49.90".parse().unwrap(),
            stock: 1,
            active: false,
            created_at: updated,
            updated_at: updated,
        };
        let values = ProductValues::from(&product);
        let update = diesel::update(product::table.find(3_i64)).set(&values);

        let sql = diesel::debug_query::<Pg, _>(&update).to_string();

        let (assignments, _) = sql.split_once(" WHERE ").unwrap();
        assert!(!assignments.contains("\"id\""), "{sql}");
        assert!(!assignments.contains("\"created_at\""), "{sql}");
        assert!(assignments.contains("\"description\" = $3"), "{sql}");
        assert_eq!(values.updated_at, updated);
        assert_eq!(values.description, None);
    }
}

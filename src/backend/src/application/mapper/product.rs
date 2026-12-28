//! Mappatura command -> modello e modello -> result (`ProductCommandMapper`, `ProductResultMapper`).

use chrono::{DateTime, Utc};

use crate::application::command::product::{
    CreateProductCommand, ImportProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

pub fn to_new_product(command: CreateProductCommand, now: DateTime<Utc>) -> Product {
    Product {
        id: None,
        sku: command.sku,
        name: command.name,
        description: command.description,
        category: command.category,
        price: command.price,
        stock: command.stock,
        active: command.active,
        created_at: now,
        updated_at: now,
    }
}

pub fn imported_to_new_product(command: ImportProductCommand, now: DateTime<Utc>) -> Product {
    Product {
        id: None,
        sku: command.sku,
        name: command.name,
        description: command.description,
        category: command.category,
        price: command.price,
        stock: command.stock,
        active: command.active,
        created_at: now,
        updated_at: now,
    }
}

/// PUT: sovrascrive tutto tranne `id` e `created_at`.
pub fn replace(command: ReplaceProductCommand, now: DateTime<Utc>, product: &mut Product) {
    product.sku = command.sku;
    product.name = command.name;
    product.description = command.description;
    product.category = command.category;
    product.price = command.price;
    product.stock = command.stock;
    product.active = command.active;
    product.updated_at = now;
}

/// PATCH: i campi `None` restano invariati.
pub fn patch(command: PatchProductCommand, now: DateTime<Utc>, product: &mut Product) {
    if let Some(sku) = command.sku {
        product.sku = sku;
    }
    if let Some(name) = command.name {
        product.name = name;
    }
    if let Some(description) = command.description {
        product.description = Some(description);
    }
    if let Some(category) = command.category {
        product.category = category;
    }
    if let Some(price) = command.price {
        product.price = price;
    }
    if let Some(stock) = command.stock {
        product.stock = stock;
    }
    if let Some(active) = command.active {
        product.active = active;
    }
    product.updated_at = now;
}

/// Un result descrive solo prodotti persistiti: l'id mancante e' un errore di programmazione.
pub fn to_result(product: Product) -> Result<ProductResult, DomainError> {
    let id = product
        .id
        .ok_or_else(|| DomainError::IllegalState("Product without id".into()))?;
    Ok(ProductResult {
        id,
        sku: product.sku,
        name: product.name,
        description: product.description,
        category: product.category,
        price: product.price,
        stock: product.stock,
        active: product.active,
        created_at: product.created_at,
        updated_at: product.updated_at,
    })
}

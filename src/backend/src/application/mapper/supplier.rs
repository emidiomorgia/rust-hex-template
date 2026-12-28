//! Applicazione dei command al modello `Supplier` e conversione in risultato. Solo copia dei campi:
//! le regole (unicita' del codice, esistenza) restano nel service.

use chrono::{DateTime, Utc};

use crate::application::command::supplier::{
    CreateSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::domain::model::Supplier;

pub fn to_new_supplier(command: CreateSupplierCommand, now: DateTime<Utc>) -> Supplier {
    Supplier {
        id: None,
        code: command.code,
        name: command.name,
        email: command.email,
        country: command.country,
        categories: command.categories,
        active: command.active,
        created_at: now,
        updated_at: now,
    }
}

/// PUT: sovrascrive tutto tranne id e data di creazione.
pub fn replace(command: ReplaceSupplierCommand, now: DateTime<Utc>, supplier: &mut Supplier) {
    supplier.code = command.code;
    supplier.name = command.name;
    supplier.email = command.email;
    supplier.country = command.country;
    supplier.categories = command.categories;
    supplier.active = command.active;
    supplier.updated_at = now;
}

/// PATCH: i campi `None` restano invariati.
pub fn patch(command: PatchSupplierCommand, now: DateTime<Utc>, supplier: &mut Supplier) {
    if let Some(code) = command.code {
        supplier.code = code;
    }
    if let Some(name) = command.name {
        supplier.name = name;
    }
    if let Some(email) = command.email {
        supplier.email = email;
    }
    if let Some(country) = command.country {
        supplier.country = country;
    }
    if let Some(categories) = command.categories {
        supplier.categories = categories;
    }
    if let Some(active) = command.active {
        supplier.active = active;
    }
    supplier.updated_at = now;
}

pub fn to_result(supplier: Supplier) -> SupplierResult {
    SupplierResult {
        // Un fornitore restituito dal repository ha sempre l'id
        id: supplier.id.unwrap_or_default(),
        code: supplier.code,
        name: supplier.name,
        email: supplier.email,
        country: supplier.country,
        categories: supplier.categories,
        active: supplier.active,
        created_at: supplier.created_at,
        updated_at: supplier.updated_at,
    }
}

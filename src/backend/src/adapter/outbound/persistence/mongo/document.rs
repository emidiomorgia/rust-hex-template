//! Documento della collection `supplier`, condiviso dagli adapter sincrono e asincrono.

use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use mongodb::bson::{Bson, DateTime as BsonDateTime, Document, doc};

use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

pub const SUPPLIER_COLLECTION: &str = "supplier";

/// Le date restano `chrono` fino alla scrittura: come in Java il valore restituito da un salvataggio
/// ha la precisione piena, mentre lo store conserva i millisecondi.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SupplierDocument {
    pub id: Option<ObjectId>,
    pub code: String,
    pub name: String,
    pub email: String,
    pub country: String,
    pub categories: Vec<String>,
    pub active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl SupplierDocument {
    pub fn to_domain(&self) -> Supplier {
        Supplier {
            id: self.id.map(|id| id.to_hex()),
            code: self.code.clone(),
            name: self.name.clone(),
            email: self.email.clone(),
            country: self.country.clone(),
            categories: self.categories.clone(),
            active: self.active,
            created_at: self.created_at.unwrap_or_default(),
            updated_at: self.updated_at.unwrap_or_default(),
        }
    }

    /// Copia lo stato del modello sul documento: l'id non cambia e `created_at` si imposta solo al
    /// primo salvataggio.
    pub fn copy_from(&mut self, supplier: &Supplier) {
        self.code.clone_from(&supplier.code);
        self.name.clone_from(&supplier.name);
        self.email.clone_from(&supplier.email);
        self.country.clone_from(&supplier.country);
        self.categories.clone_from(&supplier.categories);
        self.active = supplier.active;
        self.created_at.get_or_insert(supplier.created_at);
        self.updated_at = Some(supplier.updated_at);
    }

    /// Senza `_id` se non ancora assegnato: lo genera il driver all'inserimento.
    pub fn to_bson(&self) -> Document {
        let mut document = Document::new();
        if let Some(id) = self.id {
            document.insert("_id", id);
        }
        document.extend(doc! {
            "code": &self.code,
            "name": &self.name,
            "email": &self.email,
            "country": &self.country,
            "categories": &self.categories,
            "active": self.active,
            "createdAt": to_bson_date(self.created_at),
            "updatedAt": to_bson_date(self.updated_at),
        });
        document
    }

    /// Campi assenti o null restano al default; un tipo inatteso e' un errore dello store.
    pub fn from_bson(document: &Document) -> Result<Self, DomainError> {
        let text =
            |key| field(document, key, Bson::as_str).map(|v| v.unwrap_or_default().to_owned());
        let date = |key| {
            field(document, key, Bson::as_datetime)
                .map(|v| v.and_then(|d| DateTime::from_timestamp_millis(d.timestamp_millis())))
        };
        let categories = field(document, "categories", Bson::as_array)?
            .into_iter()
            .flatten()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| unexpected("categories"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: field(document, "_id", Bson::as_object_id)?,
            code: text("code")?,
            name: text("name")?,
            email: text("email")?,
            country: text("country")?,
            categories,
            active: field(document, "active", Bson::as_bool)?.unwrap_or_default(),
            created_at: date("createdAt")?,
            updated_at: date("updatedAt")?,
        })
    }
}

fn field<'a, T>(
    document: &'a Document,
    key: &str,
    read: impl FnOnce(&'a Bson) -> Option<T>,
) -> Result<Option<T>, DomainError> {
    match document.get(key) {
        None | Some(Bson::Null) => Ok(None),
        Some(value) => read(value).map(Some).ok_or_else(|| unexpected(key)),
    }
}

fn unexpected(key: &str) -> DomainError {
    DomainError::infrastructure(format!(
        "tipo inatteso per il campo '{key}' di un fornitore"
    ))
}

fn to_bson_date(value: Option<DateTime<Utc>>) -> Bson {
    value.map_or(Bson::Null, |d| {
        Bson::DateTime(BsonDateTime::from_millis(d.timestamp_millis()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn created() -> DateTime<Utc> {
        "2026-01-01T00:00:00Z".parse().unwrap()
    }

    fn updated() -> DateTime<Utc> {
        "2026-02-01T00:00:00Z".parse().unwrap()
    }

    #[test]
    fn copy_to_new_document_and_back_converts_object_id() {
        let supplier = Supplier {
            id: None,
            code: "SUP-1".into(),
            name: "Periferiche Srl".into(),
            email: "a@b.it".into(),
            country: "IT".into(),
            categories: vec!["audio".into()],
            active: true,
            created_at: created(),
            updated_at: created(),
        };
        let mut document = SupplierDocument::default();

        document.copy_from(&supplier);
        let generated = ObjectId::new();
        document.id = Some(generated); // simula l'ObjectId assegnato da MongoDB
        let back = document.to_domain();

        assert_eq!(back.id, Some(generated.to_hex()));
        assert_eq!(back.code, "SUP-1");
        assert_eq!(back.categories, ["audio"]);
        assert_ne!(back.categories.as_ptr(), document.categories.as_ptr());
        assert_eq!(back.created_at, created());

        // Nel documento BSON le date sono native e il giro completo non perde nulla
        let bson = document.to_bson();
        assert!(bson.get_datetime("createdAt").is_ok());
        assert_eq!(bson.get_object_id("_id").unwrap(), generated);
        assert_eq!(SupplierDocument::from_bson(&bson).unwrap(), document);
    }

    #[test]
    fn copy_to_existing_document_preserves_id_and_created_at() {
        let id = ObjectId::new();
        let mut document = SupplierDocument {
            id: Some(id),
            created_at: Some(created()),
            categories: vec!["old".into()],
            ..Default::default()
        };

        let supplier = Supplier {
            id: Some(id.to_hex()),
            code: "SUP-2".into(),
            name: "Altro".into(),
            email: "c@d.it".into(),
            country: "FR".into(),
            categories: vec!["new".into()],
            active: false,
            created_at: updated(),
            updated_at: updated(),
        };
        document.copy_from(&supplier);

        assert_eq!(document.id, Some(id));
        assert_eq!(document.created_at, Some(created()));
        assert_eq!(document.updated_at, Some(updated()));
        assert_eq!(document.categories, ["new"]);
    }

    #[test]
    fn null_object_id_maps_to_null() {
        assert_eq!(SupplierDocument::default().to_domain().id, None);
    }
}

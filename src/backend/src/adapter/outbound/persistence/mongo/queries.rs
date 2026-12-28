//! Filtro BSON, ordinamento e conversioni condivisi dagli adapter MongoDB sincrono e asincrono.

use std::error::Error;

use mongodb::bson::oid::ObjectId;
use mongodb::bson::{Bson, Document, Regex, doc};
use mongodb::error::{ErrorKind, WriteFailure};

use crate::application::pagination::{PageRequest, SortDirection};
use crate::application::port::outbound::SupplierSearchCriteria;
use crate::domain::exception::DomainError;

/// Codici E11000 (vecchi e nuovi) che il driver Java classifica come chiave duplicata.
const DUPLICATE_KEY_CODES: [i32; 3] = [11000, 11001, 12582];

/// Un id che non e' un ObjectId valido non puo' esistere: equivale a "non trovato".
pub fn to_object_id(id: &str) -> Option<ObjectId> {
    ObjectId::parse_str(id).ok()
}

pub fn by_id(id: ObjectId) -> Document {
    doc! {"_id": id}
}

pub fn by_code(code: &str) -> Document {
    doc! {"code": code}
}

/// Violazione dell'indice unique.
pub fn is_duplicate_key(failure: &(dyn Error + 'static)) -> bool {
    let Some(error) = failure.downcast_ref::<mongodb::error::Error>() else {
        return false;
    };
    matches!(
        &*error.kind,
        ErrorKind::Write(WriteFailure::WriteError(e)) if DUPLICATE_KEY_CODES.contains(&e.code)
    )
}

/// Fallisce solo se il nome contiene un carattere NUL, che BSON non ammette in una regex.
pub fn to_filter(criteria: &SupplierSearchCriteria) -> Result<Document, DomainError> {
    let mut filters = Vec::new();
    if let Some(name) = &criteria.name {
        // escape: l'input dell'utente non viene interpretato come regex
        let regex = Regex {
            pattern: regex::escape(name)
                .try_into()
                .map_err(DomainError::infrastructure)?,
            options: "i"
                .to_owned()
                .try_into()
                .map_err(DomainError::infrastructure)?,
        };
        filters.push(doc! {"name": Bson::RegularExpression(regex)});
    }
    if let Some(country) = &criteria.country {
        filters.push(doc! {"country": country});
    }
    if let Some(category) = &criteria.category {
        // su un campo array l'uguaglianza significa "l'array contiene il valore"
        filters.push(doc! {"categories": category});
    }
    if let Some(active) = criteria.active {
        filters.push(doc! {"active": active});
    }
    Ok(if filters.is_empty() {
        Document::new()
    } else {
        doc! {"$and": filters}
    })
}

pub fn to_sort(page: &PageRequest) -> Document {
    // Whitelist campo logico -> campo del documento
    let field = match page.sort_by() {
        Some("name") => "name",
        Some("code") => "code",
        Some("createdAt") => "createdAt",
        _ => "_id",
    };
    let direction = match page.direction() {
        SortDirection::Asc => 1,
        SortDirection::Desc => -1,
    };
    let mut sort = doc! {field: direction};
    // _id come secondo criterio rende la paginazione deterministica (se e' gia' il primo, lo sostituisce)
    sort.insert("_id", 1);
    sort
}

#[cfg(test)]
pub(super) mod tests {
    use mongodb::bson::deserialize_from_document;
    use mongodb::error::WriteError;

    use super::*;

    /// Errore di scrittura come lo restituisce il server.
    pub fn write_error(code: i32, message: &str) -> mongodb::error::Error {
        let error: WriteError =
            deserialize_from_document(doc! {"code": code, "errmsg": message}).unwrap();
        ErrorKind::Write(WriteFailure::WriteError(error)).into()
    }

    fn page(sort_by: &str, direction: SortDirection) -> PageRequest {
        PageRequest::new(0, 1, Some(sort_by.into()), direction).unwrap()
    }

    #[test]
    fn empty_criteria_gives_empty_filter() {
        let filter = to_filter(&SupplierSearchCriteria::default()).unwrap();
        assert_eq!(filter, Document::new());
    }

    #[test]
    fn category_and_country_are_equality_filters() {
        let criteria = SupplierSearchCriteria {
            country: Some("IT".into()),
            category: Some("audio".into()),
            ..Default::default()
        };
        assert_eq!(
            to_filter(&criteria).unwrap(),
            doc! {"$and": [{"country": "IT"}, {"categories": "audio"}]}
        );
    }

    #[test]
    fn sort_falls_back_to_id() {
        assert_eq!(
            to_sort(&page("unknown", SortDirection::Asc)),
            doc! {"_id": 1}
        );
        assert_eq!(
            to_sort(&page("code", SortDirection::Desc)),
            doc! {"code": -1, "_id": 1}
        );
    }

    #[test]
    fn invalid_object_id_is_empty() {
        assert!(to_object_id("nope").is_none());
        assert!(to_object_id("").is_none());
        assert!(to_object_id("665f1c2e8a1b2c3d4e5f6789").is_some());
    }

    #[test]
    fn recognises_duplicate_key_errors() {
        assert!(is_duplicate_key(&write_error(
            11000,
            "E11000 duplicate key"
        )));
        assert!(!is_duplicate_key(&write_error(121, "validation failed")));
        assert!(!is_duplicate_key(&std::io::Error::other("altro")));
    }
}

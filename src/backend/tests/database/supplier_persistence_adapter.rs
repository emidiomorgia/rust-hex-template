//! Porting di `SupplierPersistenceAdapterTest`: adapter sincrono contro un MongoDB reale.
//! Il driver sincrono non si puo' chiamare da un task async, quindi i test sono `#[test]` semplici.

use catalog::adapter::outbound::persistence::mongo::document::SUPPLIER_COLLECTION;
use catalog::adapter::outbound::persistence::mongo::supplier::SupplierPersistenceAdapter;
use catalog::application::pagination::{PageRequest, PageResult, SortDirection};
use catalog::application::port::outbound::{SupplierRepository, SupplierSearchCriteria};
use catalog::domain::exception::DomainError;
use catalog::domain::model::Supplier;
use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use mongodb::bson::{Document, doc};

use crate::support::{sync_mongo, unique};

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

fn t1() -> DateTime<Utc> {
    "2026-01-02T10:00:00Z".parse().unwrap()
}

/// La categoria univoca isola le ricerche e permette la pulizia al termine del test.
struct Fixture {
    database: mongodb::sync::Database,
    adapter: SupplierPersistenceAdapter,
    tag: String,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Pulizia senza panic: puo' avvenire mentre il test sta gia' fallendo
        let _ = self
            .database
            .collection::<Document>(SUPPLIER_COLLECTION)
            .delete_many(doc! {"categories": &self.tag})
            .run();
    }
}

fn fixture() -> Fixture {
    let database = sync_mongo();
    SupplierPersistenceAdapter::create_indexes(&database).expect("indexes");
    Fixture {
        adapter: SupplierPersistenceAdapter::new(&database),
        database,
        tag: unique("tag").to_lowercase(),
    }
}

fn list(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

fn names(page: &PageResult<Supplier>) -> Vec<&str> {
    page.content.iter().map(|s| s.name.as_str()).collect()
}

fn page_request(page: i32, size: i32, sort_by: &str, direction: SortDirection) -> PageRequest {
    PageRequest::new(page, size, Some(sort_by.into()), direction).unwrap()
}

impl Fixture {
    fn new_supplier(
        &self,
        code: &str,
        name: &str,
        country: &str,
        active: bool,
        categories: &[&str],
    ) -> Supplier {
        let mut all = list(categories);
        all.push(self.tag.clone());
        Supplier {
            id: None,
            code: code.into(),
            name: name.into(),
            email: format!("{}@example.com", code.to_lowercase()),
            country: country.into(),
            categories: all,
            active,
            created_at: t0(),
            updated_at: t0(),
        }
    }

    fn save_new(&self, name: &str, country: &str, active: bool, categories: &[&str]) -> Supplier {
        let supplier = self.new_supplier(&unique("SUP"), name, country, active, categories);
        self.adapter.save(&supplier).unwrap()
    }

    fn find(&self, id: &str) -> Option<Supplier> {
        self.adapter.find_by_id(id).unwrap()
    }

    fn search_tagged(
        &self,
        name: Option<&str>,
        country: Option<&str>,
        active: Option<bool>,
        request: PageRequest,
    ) -> PageResult<Supplier> {
        let criteria = SupplierSearchCriteria {
            name: name.map(str::to_owned),
            country: country.map(str::to_owned),
            category: Some(self.tag.clone()),
            active,
        };
        self.adapter.search(&criteria, &request).unwrap()
    }

    fn seed_search_data(&self) {
        self.save_new("Periferiche Nord", "IT", true, &["peripherals", "audio"]);
        self.save_new("Periferiche Sud", "IT", true, &["peripherals"]);
        self.save_new("Audio France", "FR", true, &["audio"]);
        self.save_new("Periferiche Vecchie", "IT", false, &["peripherals"]);
    }
}

fn by_name() -> PageRequest {
    page_request(0, 20, "name", SortDirection::Asc)
}

#[test]
fn save_insert_assigns_object_id_and_persists_all_fields() {
    let f = fixture();
    let code = unique("SUP");
    let supplier = f.new_supplier(&code, "Periferiche Srl", "IT", true, &["audio"]);
    let saved = f.adapter.save(&supplier).unwrap();
    let id = saved.id.expect("id");
    assert!(ObjectId::parse_str(&id).is_ok());

    let loaded = f.find(&id).unwrap();

    assert_eq!(loaded.code, code);
    assert_eq!(loaded.name, "Periferiche Srl");
    assert_eq!(loaded.email, format!("{}@example.com", code.to_lowercase()));
    assert_eq!(loaded.country, "IT");
    assert_eq!(loaded.categories, list(&["audio", &f.tag]));
    assert!(loaded.active);
    assert_eq!(loaded.created_at, t0());
    assert_eq!(loaded.updated_at, t0());
}

#[test]
fn save_update_overwrites_fields_and_keeps_created_at() {
    let f = fixture();
    let mut saved = f.save_new("Periferiche Srl", "IT", true, &["audio"]);

    saved.name = "Periferiche Spa".into();
    saved.country = "FR".into();
    saved.categories = list(&["video", &f.tag]);
    saved.active = false;
    saved.created_at = t1(); // ignorato: created_at non si modifica dopo l'insert
    saved.updated_at = t1();
    f.adapter.save(&saved).unwrap();

    let loaded = f.find(saved.id.as_deref().unwrap()).unwrap();

    assert_eq!(loaded.name, "Periferiche Spa");
    assert_eq!(loaded.country, "FR");
    assert_eq!(loaded.categories, list(&["video", &f.tag]));
    assert!(!loaded.active);
    assert_eq!(loaded.created_at, t0());
    assert_eq!(loaded.updated_at, t1());
}

#[test]
fn save_update_of_missing_supplier_throws() {
    let f = fixture();
    let mut ghost = f.new_supplier(&unique("SUP"), "Fantasma", "IT", true, &[]);
    ghost.id = Some(ObjectId::new().to_hex());

    let error = f.adapter.save(&ghost).unwrap_err();

    assert!(matches!(error, DomainError::SupplierNotFound(_)));
}

#[test]
fn save_duplicate_code_violates_unique_index() {
    let f = fixture();
    let code = unique("SUP");
    f.adapter
        .save(&f.new_supplier(&code, "Primo", "IT", true, &[]))
        .unwrap();

    let error = f
        .adapter
        .save(&f.new_supplier(&code, "Secondo", "IT", true, &[]))
        .unwrap_err();

    assert!(matches!(error, DomainError::DuplicateSupplierCode(c) if c == code));
}

#[test]
fn find_missing_or_malformed_id_returns_empty() {
    let f = fixture();
    assert!(f.find(&ObjectId::new().to_hex()).is_none());
    assert!(f.find("non-un-object-id").is_none());
}

#[test]
fn exists_by_code() {
    let f = fixture();
    let saved = f.save_new("Periferiche Srl", "IT", true, &[]);

    assert!(f.adapter.exists_by_code(&saved.code).unwrap());
    assert!(!f.adapter.exists_by_code(&unique("NOPE")).unwrap());
}

#[test]
fn delete_existing_and_missing() {
    let f = fixture();
    let id = f
        .save_new("Periferiche Srl", "IT", true, &[])
        .id
        .expect("id");

    assert!(f.adapter.delete_by_id(&id).unwrap());
    assert!(f.find(&id).is_none());
    assert!(!f.adapter.delete_by_id(&id).unwrap());
}

#[test]
fn search_category_only_returns_all_tagged_suppliers() {
    let f = fixture();
    f.seed_search_data();

    let page = f.search_tagged(None, None, None, by_name());

    assert_eq!(page.total_elements, 4);
    assert_eq!(
        names(&page),
        [
            "Audio France",
            "Periferiche Nord",
            "Periferiche Sud",
            "Periferiche Vecchie"
        ]
    );
}

#[test]
fn search_name_filter_is_case_insensitive_contains() {
    let f = fixture();
    f.seed_search_data();

    let page = f.search_tagged(Some("CHE S"), None, None, by_name());

    assert_eq!(names(&page), ["Periferiche Sud"]);
}

#[test]
fn search_name_filter_is_not_interpreted_as_regex() {
    let f = fixture();
    f.seed_search_data();

    let page = f.search_tagged(Some(".*"), None, None, by_name());

    assert_eq!(page.total_elements, 0);
}

#[test]
fn search_category_matches_element_of_array() {
    let f = fixture();
    f.seed_search_data();

    let criteria = SupplierSearchCriteria {
        category: Some("audio".into()),
        ..Default::default()
    };
    let page = f
        .adapter
        .search(&criteria, &page_request(0, 100, "name", SortDirection::Asc))
        .unwrap();

    assert!(names(&page).contains(&"Audio France"));
    assert!(names(&page).contains(&"Periferiche Nord"));
    assert!(!names(&page).contains(&"Periferiche Sud"));
}

#[test]
fn search_combined_filters_sorted_desc() {
    let f = fixture();
    f.seed_search_data();

    let page = f.search_tagged(
        Some("periferiche"),
        Some("IT"),
        Some(true),
        page_request(0, 20, "name", SortDirection::Desc),
    );

    assert_eq!(names(&page), ["Periferiche Sud", "Periferiche Nord"]);
}

#[test]
fn search_paginates_with_total_count() {
    let f = fixture();
    f.seed_search_data();

    let first = f.search_tagged(
        None,
        None,
        None,
        page_request(0, 3, "name", SortDirection::Asc),
    );
    let second = f.search_tagged(
        None,
        None,
        None,
        page_request(1, 3, "name", SortDirection::Asc),
    );

    assert_eq!(first.total_elements, 4);
    assert_eq!(first.total_pages(), 2);
    assert_eq!(first.content.len(), 3);
    assert_eq!(names(&second), ["Periferiche Vecchie"]);
}

#[test]
fn search_unknown_sort_field_falls_back_to_insertion_order() {
    let f = fixture();
    f.seed_search_data();

    let page = f.search_tagged(
        None,
        None,
        None,
        page_request(0, 20, "$where", SortDirection::Asc),
    );

    assert_eq!(
        names(&page),
        [
            "Periferiche Nord",
            "Periferiche Sud",
            "Audio France",
            "Periferiche Vecchie"
        ]
    );
}

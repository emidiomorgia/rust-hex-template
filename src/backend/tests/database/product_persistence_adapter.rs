//! Porting di `ProductPersistenceAdapterTest` su PostgreSQL reale. Ogni test lavora in una
//! transazione annullata alla fine, con SKU e categoria univoci.

use catalog::adapter::outbound::persistence::postgres::diesel::product::DieselProductRepository;
use catalog::adapter::outbound::persistence::postgres::diesel::{
    ConnectionSource, DieselTransaction,
};
use catalog::application::pagination::{PageRequest, PageResult, SortDirection};
use catalog::application::port::outbound::{ProductRepository, ProductSearchCriteria};
use catalog::domain::exception::DomainError;
use catalog::domain::model::Product;
use chrono::{DateTime, Utc};

use crate::support::{diesel_pool, unique};

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

fn t1() -> DateTime<Utc> {
    "2026-01-02T10:00:00Z".parse().unwrap()
}

struct Fixture {
    adapter: DieselProductRepository,
    category: String,
}

/// La transazione vive quanto l'adapter: al rilascio viene annullata.
fn fixture() -> Fixture {
    let transaction = DieselTransaction::begin(&diesel_pool()).unwrap();
    Fixture {
        adapter: DieselProductRepository::new(ConnectionSource::Transaction(transaction)),
        category: unique("cat"),
    }
}

impl Fixture {
    fn new_product(&self, sku: &str, name: &str, price: &str, active: bool) -> Product {
        Product {
            id: None,
            sku: sku.into(),
            name: name.into(),
            description: Some(format!("desc {name}")),
            category: self.category.clone(),
            price: price.parse().unwrap(),
            stock: 10,
            active,
            created_at: t0(),
            updated_at: t0(),
        }
    }

    fn save_new(&self, name: &str, price: &str, active: bool) -> Product {
        let product = self.new_product(&unique("SKU"), name, price, active);
        self.adapter.save(&product).unwrap()
    }

    fn load(&self, id: Option<i64>) -> Option<Product> {
        self.adapter.find_by_id(id.unwrap()).unwrap()
    }

    fn seed(&self) {
        self.save_new("Mouse ottico", "15.00", true);
        self.save_new("Mouse wireless", "35.00", true);
        self.save_new("Monitor 27", "299.00", true);
        self.save_new("Mouse vintage", "5.00", false);
    }

    fn criteria(&self) -> ProductSearchCriteria {
        ProductSearchCriteria {
            category: Some(self.category.clone()),
            ..Default::default()
        }
    }

    fn search(
        &self,
        criteria: ProductSearchCriteria,
        page: i32,
        size: i32,
        sort_by: &str,
        direction: SortDirection,
    ) -> PageResult<Product> {
        let request = PageRequest::new(page, size, Some(sort_by.into()), direction).unwrap();
        self.adapter.search(&criteria, &request).unwrap()
    }

    /// Prima pagina per nome crescente.
    fn by_name(&self, criteria: ProductSearchCriteria) -> PageResult<Product> {
        self.search(criteria, 0, 20, "name", SortDirection::Asc)
    }
}

fn names(page: &PageResult<Product>) -> Vec<&str> {
    page.content.iter().map(|p| p.name.as_str()).collect()
}

fn price(value: &str) -> Option<bigdecimal::BigDecimal> {
    Some(value.parse().unwrap())
}

#[test]
fn save_insert_assigns_id_and_persists_all_fields() {
    let f = fixture();
    let sku = unique("SKU");

    let saved = f
        .adapter
        .save(&f.new_product(&sku, "Mouse", "19.90", true))
        .unwrap();
    assert!(saved.id.is_some());
    let loaded = f.load(saved.id).unwrap();

    assert_eq!(loaded.sku, sku);
    assert_eq!(loaded.name, "Mouse");
    assert_eq!(loaded.description.as_deref(), Some("desc Mouse"));
    assert_eq!(loaded.category, f.category);
    assert_eq!(Some(loaded.price), price("19.90"));
    assert_eq!(loaded.stock, 10);
    assert!(loaded.active);
    assert_eq!(loaded.created_at, t0());
    assert_eq!(loaded.updated_at, t0());
}

#[test]
fn save_update_overwrites_fields_and_keeps_created_at() {
    let f = fixture();
    let mut saved = f.save_new("Mouse", "19.90", true);

    saved.name = "Mouse Pro".into();
    saved.description = None;
    saved.price = "39.90".parse().unwrap();
    saved.active = false;
    saved.created_at = t1(); // ignorato: created_at non si modifica dopo l'insert
    saved.updated_at = t1();
    f.adapter.save(&saved).unwrap();
    let loaded = f.load(saved.id).unwrap();

    assert_eq!(loaded.name, "Mouse Pro");
    assert_eq!(loaded.description, None);
    assert_eq!(Some(loaded.price), price("39.90"));
    assert!(!loaded.active);
    assert_eq!(loaded.created_at, t0());
    assert_eq!(loaded.updated_at, t1());
}

#[test]
fn save_update_of_missing_product_throws() {
    let f = fixture();
    let mut ghost = f.new_product(&unique("SKU"), "Fantasma", "1.00", true);
    ghost.id = Some(i64::MAX);

    let error = f.adapter.save(&ghost).unwrap_err();

    assert!(matches!(error, DomainError::ProductNotFound(i64::MAX)));
}

#[test]
fn save_duplicate_sku_violates_unique_constraint() {
    let f = fixture();
    let sku = unique("SKU");
    f.adapter
        .save(&f.new_product(&sku, "Mouse", "19.90", true))
        .unwrap();

    let error = f
        .adapter
        .save(&f.new_product(&sku, "Altro", "5.00", true))
        .unwrap_err();

    assert!(matches!(error, DomainError::Infrastructure(_)), "{error:?}");
    assert!(error.to_string().contains("uk_product_sku"), "{error}");
}

#[test]
fn find_missing_returns_empty() {
    assert!(fixture().load(Some(i64::MAX)).is_none());
}

#[test]
fn exists_by_sku() {
    let f = fixture();
    let saved = f.save_new("Mouse", "19.90", true);

    assert!(f.adapter.exists_by_sku(&saved.sku).unwrap());
    assert!(!f.adapter.exists_by_sku(&unique("NOPE")).unwrap());
}

#[test]
fn delete_existing_and_missing() {
    let f = fixture();
    let saved = f.save_new("Mouse", "19.90", true);
    let id = saved.id.unwrap();

    assert!(f.adapter.delete_by_id(id).unwrap());
    assert!(f.load(saved.id).is_none());
    assert!(!f.adapter.delete_by_id(id).unwrap());
}

#[test]
fn search_category_only_returns_all_products_of_category() {
    let f = fixture();
    f.seed();

    let page = f.by_name(f.criteria());

    assert_eq!(page.total_elements, 4);
    assert_eq!(
        names(&page),
        [
            "Monitor 27",
            "Mouse ottico",
            "Mouse vintage",
            "Mouse wireless"
        ]
    );
}

#[test]
fn search_category_match_is_case_insensitive() {
    let f = fixture();
    f.seed();

    let page = f.by_name(ProductSearchCriteria {
        category: Some(f.category.to_uppercase()),
        ..Default::default()
    });

    assert_eq!(page.total_elements, 4);
}

#[test]
fn search_name_filter_is_case_insensitive_contains() {
    let f = fixture();
    f.seed();

    let page = f.by_name(ProductSearchCriteria {
        name: Some("MOUSE".into()),
        ..f.criteria()
    });

    assert_eq!(
        names(&page),
        ["Mouse ottico", "Mouse vintage", "Mouse wireless"]
    );
}

#[test]
fn search_price_range_is_inclusive() {
    let f = fixture();
    f.seed();
    let criteria = ProductSearchCriteria {
        min_price: price("15.00"),
        max_price: price("35.00"),
        ..f.criteria()
    };

    let page = f.search(criteria, 0, 20, "price", SortDirection::Asc);

    assert_eq!(names(&page), ["Mouse ottico", "Mouse wireless"]);
}

#[test]
fn search_active_filter() {
    let f = fixture();
    f.seed();

    let page = f.by_name(ProductSearchCriteria {
        active: Some(false),
        ..f.criteria()
    });

    assert_eq!(names(&page), ["Mouse vintage"]);
}

#[test]
fn search_combined_filters_sorted_by_price_desc() {
    let f = fixture();
    f.seed();
    let criteria = ProductSearchCriteria {
        name: Some("mouse".into()),
        min_price: price("10"),
        max_price: price("40"),
        active: Some(true),
        ..f.criteria()
    };

    let page = f.search(criteria, 0, 20, "price", SortDirection::Desc);

    assert_eq!(page.total_elements, 2);
    assert_eq!(names(&page), ["Mouse wireless", "Mouse ottico"]);
}

#[test]
fn search_paginates_with_total_count() {
    let f = fixture();
    f.seed();

    let first = f.search(f.criteria(), 0, 3, "price", SortDirection::Asc);
    let second = f.search(f.criteria(), 1, 3, "price", SortDirection::Asc);

    assert_eq!(first.total_elements, 4);
    assert_eq!(first.total_pages(), 2);
    assert_eq!(
        names(&first),
        ["Mouse vintage", "Mouse ottico", "Mouse wireless"]
    );
    assert_eq!(names(&second), ["Monitor 27"]);
}

#[test]
fn search_unknown_sort_field_falls_back_to_id() {
    let f = fixture();
    f.seed();

    let page = f.search(
        f.criteria(),
        0,
        20,
        "description; drop table product",
        SortDirection::Asc,
    );

    assert_eq!(
        names(&page),
        [
            "Mouse ottico",
            "Mouse wireless",
            "Monitor 27",
            "Mouse vintage"
        ]
    );
}

#[test]
fn search_no_match_returns_empty_page() {
    let f = fixture();
    f.seed();

    let page = f.by_name(ProductSearchCriteria {
        name: Some("inesistente".into()),
        ..f.criteria()
    });

    assert!(page.content.is_empty());
    assert_eq!(page.total_elements, 0);
}

/// Casi di `ProductPersistenceAdapterUnitTest` che, senza un repository da simulare, richiedono il
/// database.
mod unit {
    use super::*;

    mod save {
        use super::*;

        #[test]
        fn insert_persists_new_entity_and_returns_generated_id() {
            let f = fixture();
            let mut product = f.new_product(&unique("SKU"), "Mouse", "29.90", false);
            product.stock = 3;

            let saved = f.adapter.save(&product).unwrap();

            assert!(saved.id.is_some_and(|id| id > 0));
            assert_eq!(saved.name, "Mouse");
            let persisted = f.load(saved.id).unwrap();
            assert_eq!(persisted.sku, product.sku);
            assert_eq!(Some(persisted.price), price("29.90"));
            assert!(!persisted.active);
            assert_eq!(persisted.created_at, t0());
        }

        #[test]
        fn update_copies_state_on_managed_entity_and_keeps_created_at() {
            let f = fixture();
            let existing = f.save_new("Vecchio", "19.90", true);
            let sku = unique("SKU");
            let mut product = f.new_product(&sku, "Mouse", "29.90", false);
            product.id = existing.id;
            product.stock = 3;
            product.created_at = t1();
            product.updated_at = t1();

            let saved = f.adapter.save(&product).unwrap();

            let stored = f.load(existing.id).unwrap();
            assert_eq!(stored.id, existing.id);
            assert_eq!(stored.sku, sku);
            assert_eq!(stored.name, "Mouse");
            assert_eq!(stored.stock, 3);
            assert_eq!(stored.created_at, t0());
            assert_eq!(stored.updated_at, t1());
            assert_eq!(saved.created_at, t0());
        }

        #[test]
        fn update_of_missing_entity_throws_and_does_not_flush() {
            let f = fixture();
            let mut product = f.new_product(&unique("SKU"), "Mouse", "29.90", false);
            product.id = Some(i64::MAX - 1);

            let error = f.adapter.save(&product).unwrap_err();

            assert!(matches!(error, DomainError::ProductNotFound(id) if id == i64::MAX - 1));
            assert!(!f.adapter.exists_by_sku(&product.sku).unwrap());
        }
    }

    mod lookup {
        use super::*;

        #[test]
        fn find_by_id_maps_entity() {
            let f = fixture();
            let saved = f.save_new("Mouse", "19.90", true);

            let product = f.load(saved.id).unwrap();

            assert_eq!(product.id, saved.id);
            assert_eq!(product.sku, saved.sku);
            assert_eq!(product.description.as_deref(), Some("desc Mouse"));
        }

        #[test]
        fn find_by_id_missing_returns_empty() {
            assert!(fixture().load(Some(i64::MAX - 1)).is_none());
        }

        #[test]
        fn exists_by_sku_counts_matching_rows() {
            let f = fixture();
            let saved = f.save_new("Mouse", "19.90", true);

            assert!(f.adapter.exists_by_sku(&saved.sku).unwrap());
            assert!(!f.adapter.exists_by_sku(&unique("NOPE")).unwrap());
        }

        #[test]
        fn delete_by_id_delegates_result() {
            let f = fixture();
            let saved = f.save_new("Mouse", "19.90", true);

            assert!(f.adapter.delete_by_id(saved.id.unwrap()).unwrap());
            assert!(!f.adapter.delete_by_id(i64::MAX - 1).unwrap());
        }

        #[test]
        fn entity_without_description_maps_to_null() {
            let f = fixture();
            let mut product = f.new_product(&unique("SKU"), "Mouse", "19.90", true);
            product.description = None;
            let saved = f.adapter.save(&product).unwrap();

            assert_eq!(f.load(saved.id).unwrap().description, None);
        }
    }
}

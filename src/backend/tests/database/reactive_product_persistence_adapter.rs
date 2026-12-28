//! Porting di `ReactiveProductPersistenceAdapterTest` su PostgreSQL reale, stessa tabella dello stack
//! bloccante. Ogni operazione e' confermata: l'isolamento viene da categoria e SKU univoci.

use catalog::adapter::outbound::persistence::postgres::sqlx::product::SqlxProductRepository;
use catalog::application::pagination::{PageRequest, SortDirection};
use catalog::application::port::outbound::ProductSearchCriteria;
use catalog::application::port::outbound::reactive::ReactiveProductRepository;
use catalog::domain::exception::DomainError;
use catalog::domain::model::Product;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;

use crate::support::{sqlx_pool, unique};

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

fn t1() -> DateTime<Utc> {
    "2026-01-02T10:00:00Z".parse().unwrap()
}

struct Fixture {
    adapter: SqlxProductRepository,
    category: String,
}

async fn fixture() -> Fixture {
    Fixture {
        adapter: SqlxProductRepository::new(sqlx_pool().await),
        category: unique("rcat"),
    }
}

impl Fixture {
    fn new_product(&self, name: &str, price: &str, active: bool) -> Product {
        Product {
            id: None,
            sku: unique("SKU"),
            name: name.into(),
            description: Some("desc".into()),
            category: self.category.clone(),
            price: price.parse().unwrap(),
            stock: 10,
            active,
            created_at: t0(),
            updated_at: t0(),
        }
    }

    async fn save_new(&self, name: &str, price: &str, active: bool) -> Product {
        let product = self.new_product(name, price, active);
        self.adapter.save(&product).await.unwrap()
    }

    async fn load(&self, id: Option<i64>) -> Option<Product> {
        self.adapter.find_by_id(id.unwrap()).await.unwrap()
    }

    fn criteria(&self) -> ProductSearchCriteria {
        ProductSearchCriteria {
            category: Some(self.category.clone()),
            ..Default::default()
        }
    }
}

#[tokio::test]
async fn save_insert_assigns_id_and_find_reads_it_back() {
    let f = fixture().await;

    let saved = f.save_new("Mouse", "19.90", true).await;
    let product = f.load(saved.id).await.unwrap();

    assert!(product.id.is_some());
    assert_eq!(product.name, "Mouse");
    assert_eq!(product.price.to_plain_string(), "19.90");
    assert_eq!(product.created_at, t0());
}

#[tokio::test]
async fn save_update_changes_fields_and_keeps_created_at() {
    let f = fixture().await;
    let mut saved = f.save_new("Mouse", "19.90", true).await;
    saved.name = "Mouse Pro".into();
    saved.created_at = t1();
    saved.updated_at = t1();

    let updated = f.adapter.save(&saved).await.unwrap();

    assert_eq!(updated.name, "Mouse Pro");
    assert_eq!(updated.created_at, t0());
    assert_eq!(updated.updated_at, t1());
}

#[tokio::test]
async fn save_of_missing_id_fails() {
    let f = fixture().await;
    let mut ghost = f.new_product("Ghost", "1.00", true);
    ghost.id = Some(i64::MAX);

    let error = f.adapter.save(&ghost).await.unwrap_err();

    assert!(matches!(error, DomainError::ProductNotFound(_)));
}

#[tokio::test]
async fn exists_by_sku_and_delete() {
    let f = fixture().await;
    let product = f.save_new("Mouse", "19.90", true).await;
    let id = product.id.unwrap();

    assert!(f.adapter.exists_by_sku(&product.sku).await.unwrap());
    assert!(f.adapter.delete_by_id(id).await.unwrap());
    assert!(!f.adapter.exists_by_sku(&product.sku).await.unwrap());
    assert!(!f.adapter.delete_by_id(id).await.unwrap());
}

#[tokio::test]
async fn search_filters_sorts_and_paginates() {
    let f = fixture().await;
    f.save_new("Mouse ottico", "15.00", true).await;
    f.save_new("Mouse wireless", "35.00", true).await;
    f.save_new("Mouse vintage", "5.00", false).await;
    let criteria = ProductSearchCriteria {
        name: Some("MOUSE".into()),
        category: Some(f.category.to_uppercase()),
        active: Some(true),
        ..Default::default()
    };
    let request = PageRequest::new(0, 1, Some("price".into()), SortDirection::Desc).unwrap();

    let page = f.adapter.search(&criteria, &request).await.unwrap();

    assert_eq!(page.total_elements, 2);
    assert_eq!(page.content.len(), 1);
    assert_eq!(page.content[0].name, "Mouse wireless");
}

#[tokio::test]
async fn stream_emits_all_matching_products_in_order() {
    let f = fixture().await;
    f.save_new("B", "20.00", true).await;
    f.save_new("A", "10.00", true).await;
    f.save_new("C", "30.00", true).await;

    let products: Vec<Product> = f
        .adapter
        .stream(f.criteria(), Some("name".into()), SortDirection::Asc)
        .try_collect()
        .await
        .unwrap();

    let names: Vec<_> = products.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["A", "B", "C"]);
}

#[tokio::test]
async fn search_on_empty_category_returns_nothing() {
    let f = fixture().await;
    let request = PageRequest::new(0, 20, Some("name".into()), SortDirection::Asc).unwrap();

    let page = f.adapter.search(&f.criteria(), &request).await.unwrap();

    assert!(page.content.is_empty());
}

/// Casi di `ReactiveProductPersistenceAdapterUnitTest` che, senza un repository da simulare,
/// richiedono il database.
mod unit {
    use super::*;

    impl Fixture {
        /// Il prodotto `product(id, updatedAt)` dell'originale, con SKU univoco.
        fn mouse_pro(&self, id: Option<i64>) -> Product {
            Product {
                id,
                sku: unique("SKU"),
                name: "Mouse Pro".into(),
                description: Some("d".into()),
                category: self.category.clone(),
                price: "29.90".parse().unwrap(),
                stock: 5,
                active: false,
                created_at: t1(),
                updated_at: t1(),
            }
        }
    }

    #[tokio::test]
    async fn find_by_id_maps_entity_or_returns_empty() {
        let f = fixture().await;
        let saved = f.save_new("Mouse", "19.90", true).await;

        assert_eq!(f.load(saved.id).await.unwrap().sku, saved.sku);
        assert!(f.load(Some(i64::MAX - 1)).await.is_none());
    }

    #[tokio::test]
    async fn exists_by_sku_counts() {
        let f = fixture().await;
        let saved = f.save_new("Mouse", "19.90", true).await;

        assert!(f.adapter.exists_by_sku(&saved.sku).await.unwrap());
        assert!(!f.adapter.exists_by_sku(&unique("NOPE")).await.unwrap());
    }

    #[tokio::test]
    async fn save_new_product_persists_and_flushes() {
        let f = fixture().await;

        let saved = f.adapter.save(&f.mouse_pro(None)).await.unwrap();

        assert!(saved.id.is_some_and(|id| id > 0));
        assert_eq!(saved.name, "Mouse Pro");
        assert_eq!(saved.created_at, t1());
        assert!(f.load(saved.id).await.is_some());
    }

    #[tokio::test]
    async fn save_existing_product_updates_managed_entity_and_keeps_created_at() {
        let f = fixture().await;
        let existing = f.save_new("Mouse", "19.90", true).await;

        let saved = f.adapter.save(&f.mouse_pro(existing.id)).await.unwrap();

        assert_eq!(f.load(existing.id).await.unwrap().name, "Mouse Pro");
        assert_eq!(saved.created_at, t0());
        assert_eq!(saved.updated_at, t1());
    }

    #[tokio::test]
    async fn save_missing_product_fails_with_not_found() {
        let f = fixture().await;
        let product = f.mouse_pro(Some(i64::MAX - 1));

        let error = f.adapter.save(&product).await.unwrap_err();

        assert!(matches!(error, DomainError::ProductNotFound(_)));
        assert!(!f.adapter.exists_by_sku(&product.sku).await.unwrap());
    }

    #[tokio::test]
    async fn delete_delegates_to_repository() {
        let f = fixture().await;
        let saved = f.save_new("Mouse", "19.90", true).await;

        assert!(f.adapter.delete_by_id(saved.id.unwrap()).await.unwrap());
    }
}

//! Porting di `ProductApplicationServiceTest`: nessun container, nessun database.

use std::sync::Arc;

use bigdecimal::BigDecimal;
use chrono::{DateTime, Duration, Utc};

use super::*;
use crate::application::pagination::SortDirection;
use crate::application::testing::MutableClock;
use crate::application::testing::product::{
    InMemoryProductRepository, InMemoryProductTransactions, RecordingProductEventPublisher,
};

struct Fixture {
    repository: InMemoryProductRepository,
    clock: Arc<MutableClock>,
    publisher: Arc<RecordingProductEventPublisher>,
    service: ProductApplicationService,
}

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

fn decimal(value: &str) -> BigDecimal {
    value.parse().unwrap()
}

fn fixture() -> Fixture {
    let repository = InMemoryProductRepository::default();
    let clock = Arc::new(MutableClock::new(t0()));
    let publisher = Arc::new(RecordingProductEventPublisher::default());
    let service = ProductApplicationService::new(
        Arc::new(repository.clone()),
        Arc::new(InMemoryProductTransactions(repository.clone())),
        publisher.clone(),
        clock.clone(),
    );
    Fixture {
        repository,
        clock,
        publisher,
        service,
    }
}

impl Fixture {
    fn try_create(
        &self,
        sku: &str,
        name: &str,
        category: &str,
        price: &str,
        active: bool,
    ) -> Result<ProductResult, DomainError> {
        self.service.create(CreateProductCommand {
            sku: sku.into(),
            name: name.into(),
            description: Some(format!("desc {name}")),
            category: category.into(),
            price: decimal(price),
            stock: 10,
            active,
        })
    }

    fn create_sample(
        &self,
        sku: &str,
        name: &str,
        category: &str,
        price: &str,
        active: bool,
    ) -> ProductResult {
        self.try_create(sku, name, category, price, active).unwrap()
    }

    fn mouse(&self) -> ProductResult {
        self.create_sample("SKU-1", "Mouse", "peripherals", "19.90", true)
    }

    fn keyboard(&self) -> ProductResult {
        self.create_sample("SKU-2", "Tastiera", "peripherals", "49.90", true)
    }
}

fn replacement(id: i64, sku: &str, name: &str, price: &str) -> ReplaceProductCommand {
    ReplaceProductCommand {
        id,
        sku: sku.into(),
        name: name.into(),
        description: Some("d".into()),
        category: "peripherals".into(),
        price: decimal(price),
        stock: 1,
        active: true,
    }
}

fn empty_patch(id: i64) -> PatchProductCommand {
    PatchProductCommand {
        id,
        sku: None,
        name: None,
        description: None,
        category: None,
        price: None,
        stock: None,
        active: None,
    }
}

mod create {
    use super::*;

    #[test]
    fn assigns_id_and_timestamps() {
        let f = fixture();

        let result = f.mouse();

        assert_eq!(result.id, 1);
        assert_eq!(result.sku, "SKU-1");
        assert_eq!(result.price, decimal("19.90"));
        assert_eq!(result.created_at, t0());
        assert_eq!(result.updated_at, t0());
        assert_eq!(f.repository.size(), 1);
    }

    #[test]
    fn rejects_duplicate_sku() {
        let f = fixture();
        f.mouse();

        let error = f
            .try_create("SKU-1", "Altro", "peripherals", "5.00", true)
            .unwrap_err();

        assert!(matches!(error, DomainError::DuplicateSku(sku) if sku == "SKU-1"));
        assert_eq!(f.repository.size(), 1);
        assert_eq!(f.publisher.created().len(), 1);
    }

    #[test]
    fn publishes_created_event_with_persisted_product() {
        let f = fixture();

        let result = f.mouse();

        let created = f.publisher.created();
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].id, Some(result.id));
        assert_eq!(created[0].sku, "SKU-1");
        assert_eq!(created[0].created_at, t0());
    }
}

mod integration_event {
    use super::*;

    #[test]
    fn replace_patch_and_delete_do_not_publish() {
        let f = fixture();
        let id = f.mouse().id;

        f.service
            .replace(replacement(id, "SKU-1", "Mouse 2", "20.00"))
            .unwrap();
        f.service
            .patch(PatchProductCommand {
                name: Some("Mouse 3".into()),
                ..empty_patch(id)
            })
            .unwrap();
        f.service.delete(DeleteProductCommand { id }).unwrap();

        assert_eq!(f.publisher.created().len(), 1);
    }
}

mod get_by_id {
    use super::*;

    #[test]
    fn returns_existing_product() {
        let f = fixture();
        let id = f.mouse().id;

        let result = f.service.get_by_id(GetProductByIdQuery { id }).unwrap();

        assert_eq!(result.name, "Mouse");
    }

    #[test]
    fn throws_when_missing() {
        let error = fixture()
            .service
            .get_by_id(GetProductByIdQuery { id: 99 })
            .unwrap_err();

        assert!(matches!(error, DomainError::ProductNotFound(99)));
    }
}

mod replace {
    use super::*;

    #[test]
    fn overwrites_all_fields_and_updates_timestamp() {
        let f = fixture();
        let id = f.mouse().id;
        let t1 = t0() + Duration::seconds(60);
        f.clock.advance(Duration::seconds(60));

        let result = f
            .service
            .replace(ReplaceProductCommand {
                id,
                sku: "SKU-1B".into(),
                name: "Mouse Pro".into(),
                description: None,
                category: "gaming".into(),
                price: decimal("39.90"),
                stock: 3,
                active: false,
            })
            .unwrap();

        assert_eq!(result.sku, "SKU-1B");
        assert_eq!(result.name, "Mouse Pro");
        assert_eq!(result.description, None);
        assert_eq!(result.category, "gaming");
        assert_eq!(result.stock, 3);
        assert!(!result.active);
        assert_eq!(result.created_at, t0());
        assert_eq!(result.updated_at, t1);
    }

    #[test]
    fn keeping_own_sku_is_allowed() {
        let f = fixture();
        let id = f.mouse().id;

        let result = f
            .service
            .replace(replacement(id, "SKU-1", "Mouse 2", "20.00"))
            .unwrap();

        assert_eq!(result.name, "Mouse 2");
    }

    #[test]
    fn rejects_sku_of_another_product() {
        let f = fixture();
        f.mouse();
        let id = f.keyboard().id;

        let error = f
            .service
            .replace(replacement(id, "SKU-1", "Tastiera", "49.90"))
            .unwrap_err();

        assert!(matches!(error, DomainError::DuplicateSku(_)));
    }

    #[test]
    fn throws_when_missing() {
        let error = fixture()
            .service
            .replace(replacement(42, "X", "X", "1"))
            .unwrap_err();

        assert!(matches!(error, DomainError::ProductNotFound(42)));
    }
}

mod patch {
    use super::*;

    #[test]
    fn changes_only_provided_fields() {
        let f = fixture();
        let original = f.mouse();
        f.clock.advance(Duration::seconds(5));

        let result = f
            .service
            .patch(PatchProductCommand {
                price: Some(decimal("14.90")),
                active: Some(false),
                ..empty_patch(original.id)
            })
            .unwrap();

        assert_eq!(result.sku, original.sku);
        assert_eq!(result.name, original.name);
        assert_eq!(result.description, original.description);
        assert_eq!(result.stock, original.stock);
        assert_eq!(result.price, decimal("14.90"));
        assert!(!result.active);
        assert_eq!(result.updated_at, t0() + Duration::seconds(5));
    }

    #[test]
    fn rejects_sku_of_another_product() {
        let f = fixture();
        f.mouse();
        let id = f.keyboard().id;

        let error = f
            .service
            .patch(PatchProductCommand {
                sku: Some("SKU-1".into()),
                ..empty_patch(id)
            })
            .unwrap_err();

        assert!(matches!(error, DomainError::DuplicateSku(_)));
    }
}

mod delete {
    use super::*;

    #[test]
    fn removes_product() {
        let f = fixture();
        let id = f.mouse().id;

        f.service.delete(DeleteProductCommand { id }).unwrap();

        assert_eq!(f.repository.size(), 0);
    }

    #[test]
    fn throws_when_missing() {
        let error = fixture()
            .service
            .delete(DeleteProductCommand { id: 7 })
            .unwrap_err();

        assert!(matches!(error, DomainError::ProductNotFound(7)));
    }
}

mod search {
    use super::*;

    fn seeded() -> Fixture {
        let f = fixture();
        f.create_sample("A-1", "Mouse ottico", "peripherals", "15.00", true);
        f.create_sample("A-2", "Mouse wireless", "peripherals", "35.00", true);
        f.create_sample("A-3", "Monitor 27", "displays", "299.00", true);
        f.create_sample("A-4", "Mouse vintage", "peripherals", "5.00", false);
        f
    }

    fn query(sort_by: &str, direction: SortDirection) -> SearchProductsQuery {
        SearchProductsQuery {
            name: None,
            category: None,
            min_price: None,
            max_price: None,
            active: None,
            page: 0,
            size: 20,
            sort_by: Some(sort_by.into()),
            direction,
        }
    }

    #[test]
    fn filters_by_name_category_price_and_active() {
        let page = seeded()
            .service
            .search(SearchProductsQuery {
                name: Some("mouse".into()),
                category: Some("PERIPHERALS".into()),
                min_price: Some(decimal("10")),
                max_price: Some(decimal("40")),
                active: Some(true),
                ..query("price", SortDirection::Desc)
            })
            .unwrap();

        assert_eq!(page.total_elements, 2);
        assert_eq!(page.content[0].sku, "A-2");
        assert_eq!(page.content[1].sku, "A-1");
    }

    #[test]
    fn paginates() {
        let page = seeded()
            .service
            .search(SearchProductsQuery {
                page: 1,
                size: 3,
                ..query("sku", SortDirection::Asc)
            })
            .unwrap();

        assert_eq!(page.total_elements, 4);
        assert_eq!(page.total_pages(), 2);
        assert_eq!(page.content.len(), 1);
        assert_eq!(page.content[0].sku, "A-4");
    }

    #[test]
    fn empty_result() {
        let page = seeded()
            .service
            .search(SearchProductsQuery {
                name: Some("inesistente".into()),
                ..query("name", SortDirection::Asc)
            })
            .unwrap();

        assert!(page.content.is_empty());
        assert_eq!(page.total_pages(), 0);
    }
}

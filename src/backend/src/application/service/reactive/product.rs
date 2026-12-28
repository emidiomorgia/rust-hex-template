//! Casi d'uso dei prodotti, versione reattiva (`ReactiveProductApplicationService`): stesse regole,
//! mapper ed errori di quella bloccante.

use std::sync::Arc;

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::BoxStream;

use crate::application::clock::Clock;
use crate::application::command::product::{
    CreateProductCommand, DeleteProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::application::mapper::product as mapper;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::inbound::reactive::ReactiveProductUseCase;
use crate::application::port::outbound::ProductSearchCriteria;
use crate::application::port::outbound::reactive::{
    ReactiveProductEventPublisher, ReactiveProductRepository, ReactiveProductTransactions,
};
use crate::application::query::product::{GetProductByIdQuery, SearchProductsQuery};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

pub struct ReactiveProductApplicationService {
    /// Letture fuori transazione; le scritture usano il repository della unit of work.
    repository: Arc<dyn ReactiveProductRepository>,
    transactions: Arc<dyn ReactiveProductTransactions>,
    publisher: Arc<dyn ReactiveProductEventPublisher>,
    clock: Arc<dyn Clock>,
}

impl ReactiveProductApplicationService {
    pub fn new(
        repository: Arc<dyn ReactiveProductRepository>,
        transactions: Arc<dyn ReactiveProductTransactions>,
        publisher: Arc<dyn ReactiveProductEventPublisher>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            repository,
            transactions,
            publisher,
            clock,
        }
    }
}

#[async_trait]
impl ReactiveProductUseCase for ReactiveProductApplicationService {
    async fn search(
        &self,
        query: SearchProductsQuery,
    ) -> Result<PageResult<ProductResult>, DomainError> {
        let request = PageRequest::new(
            query.page,
            query.size,
            query.sort_by.clone(),
            query.direction,
        )?;
        let page = self.repository.search(&criteria(query), &request).await?;
        let content = page
            .content
            .into_iter()
            .map(mapper::to_result)
            .collect::<Result<_, _>>()?;
        Ok(PageResult::new(
            content,
            page.total_elements,
            page.page,
            page.size,
        ))
    }

    fn stream(
        &self,
        query: SearchProductsQuery,
    ) -> BoxStream<'static, Result<ProductResult, DomainError>> {
        let sort_by = query.sort_by.clone();
        let direction = query.direction;
        self.repository
            .stream(criteria(query), sort_by, direction)
            .map(|product| product.and_then(mapper::to_result))
            .boxed()
    }

    async fn get_by_id(&self, query: GetProductByIdQuery) -> Result<ProductResult, DomainError> {
        mapper::to_result(load(self.repository.as_ref(), query.id).await?)
    }

    async fn create(&self, command: CreateProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin().await?;
        let products = transaction.products();
        if products.exists_by_sku(&command.sku).await? {
            return Err(DomainError::DuplicateSku(command.sku));
        }
        let product = mapper::to_new_product(command, self.clock.now());
        let saved = products.save(&product).await?;
        transaction.commit().await?;
        // Si arriva qui solo a transazione confermata
        self.publisher.publish_created(&saved).await;
        mapper::to_result(saved)
    }

    async fn replace(&self, command: ReplaceProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin().await?;
        let products = transaction.products();
        let mut product = load(products, command.id).await?;
        ensure_sku_available(products, &product, &command.sku).await?;
        mapper::replace(command, self.clock.now(), &mut product);
        let saved = products.save(&product).await?;
        transaction.commit().await?;
        mapper::to_result(saved)
    }

    async fn patch(&self, command: PatchProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin().await?;
        let products = transaction.products();
        let mut product = load(products, command.id).await?;
        if let Some(sku) = &command.sku {
            ensure_sku_available(products, &product, sku).await?;
        }
        mapper::patch(command, self.clock.now(), &mut product);
        let saved = products.save(&product).await?;
        transaction.commit().await?;
        mapper::to_result(saved)
    }

    async fn delete(&self, command: DeleteProductCommand) -> Result<(), DomainError> {
        let transaction = self.transactions.begin().await?;
        let deleted = transaction.products().delete_by_id(command.id).await?;
        transaction.commit().await?;
        if !deleted {
            return Err(DomainError::ProductNotFound(command.id));
        }
        Ok(())
    }
}

fn criteria(query: SearchProductsQuery) -> ProductSearchCriteria {
    ProductSearchCriteria {
        name: query.name,
        category: query.category,
        min_price: query.min_price,
        max_price: query.max_price,
        active: query.active,
    }
}

async fn load(products: &dyn ReactiveProductRepository, id: i64) -> Result<Product, DomainError> {
    products
        .find_by_id(id)
        .await?
        .ok_or(DomainError::ProductNotFound(id))
}

async fn ensure_sku_available(
    products: &dyn ReactiveProductRepository,
    current: &Product,
    requested: &str,
) -> Result<(), DomainError> {
    if current.sku != requested && products.exists_by_sku(requested).await? {
        return Err(DomainError::DuplicateSku(requested.to_owned()));
    }
    Ok(())
}

/// Porting di `ReactiveProductApplicationServiceTest`: nessun container, nessun database.
#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;
    use chrono::{DateTime, Duration, Utc};
    use futures::TryStreamExt;

    use super::*;
    use crate::application::pagination::SortDirection;
    use crate::application::testing::MutableClock;
    use crate::application::testing::reactive_product::{
        EventLog, InMemoryReactiveProductRepository, RecordingReactiveProductEventPublisher,
        RecordingReactiveTransactions,
    };

    struct Fixture {
        events: EventLog,
        repository: InMemoryReactiveProductRepository,
        publisher: Arc<RecordingReactiveProductEventPublisher>,
        clock: Arc<MutableClock>,
        service: ReactiveProductApplicationService,
    }

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn decimal(value: &str) -> BigDecimal {
        value.parse().unwrap()
    }

    fn fixture() -> Fixture {
        let events = EventLog::default();
        let repository = InMemoryReactiveProductRepository::default();
        let publisher = Arc::new(RecordingReactiveProductEventPublisher::new(events.clone()));
        let clock = Arc::new(MutableClock::new(t0()));
        let service = ReactiveProductApplicationService::new(
            Arc::new(repository.clone()),
            Arc::new(RecordingReactiveTransactions {
                repository: repository.clone(),
                events: events.clone(),
            }),
            publisher.clone(),
            clock.clone(),
        );
        Fixture {
            events,
            repository,
            publisher,
            clock,
            service,
        }
    }

    fn new_command(sku: &str, name: &str) -> CreateProductCommand {
        CreateProductCommand {
            sku: sku.into(),
            name: name.into(),
            description: None,
            category: "peripherals".into(),
            price: BigDecimal::from(1),
            stock: 1,
            active: true,
        }
    }

    impl Fixture {
        async fn create_sample(
            &self,
            sku: &str,
            name: &str,
            category: &str,
            price: &str,
            active: bool,
        ) -> ProductResult {
            self.service
                .create(CreateProductCommand {
                    description: Some(format!("desc {name}")),
                    category: category.into(),
                    price: decimal(price),
                    stock: 10,
                    active,
                    ..new_command(sku, name)
                })
                .await
                .unwrap()
        }

        async fn mouse(&self) -> ProductResult {
            self.create_sample("SKU-1", "Mouse", "peripherals", "19.90", true)
                .await
        }

        async fn keyboard(&self) -> ProductResult {
            self.create_sample("SKU-2", "Tastiera", "peripherals", "49.90", true)
                .await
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

    #[tokio::test]
    async fn nothing_happens_until_subscription() {
        let f = fixture();

        let pending = f.service.create(new_command("SKU-1", "Mouse"));

        assert_eq!(f.repository.size(), 0);
        assert!(f.events.entries().is_empty());

        pending.await.unwrap();
        assert_eq!(f.repository.size(), 1);
    }

    mod create {
        use super::*;

        #[tokio::test]
        async fn assigns_id_and_timestamps() {
            let f = fixture();

            let result = f.mouse().await;

            assert_eq!(result.id, 1);
            assert_eq!(result.sku, "SKU-1");
            assert_eq!(result.created_at, t0());
            assert_eq!(result.updated_at, t0());
            assert_eq!(f.repository.size(), 1);
        }

        #[tokio::test]
        async fn publishes_only_after_commit() {
            let f = fixture();

            f.mouse().await;

            assert_eq!(f.events.entries(), ["commit", "publish:SKU-1"]);
            assert_eq!(f.publisher.created().len(), 1);
        }

        #[tokio::test]
        async fn rejects_duplicate_sku_with_rollback_and_no_event() {
            let f = fixture();
            f.mouse().await;
            f.events.clear();

            let error = f
                .service
                .create(new_command("SKU-1", "Altro"))
                .await
                .unwrap_err();

            assert!(matches!(error, DomainError::DuplicateSku(_)));
            assert_eq!(f.events.entries(), ["rollback"]);
            assert_eq!(f.repository.size(), 1);
            assert_eq!(f.publisher.created().len(), 1);
        }
    }

    mod get_by_id {
        use super::*;

        #[tokio::test]
        async fn returns_existing_product() {
            let f = fixture();
            let id = f.mouse().await.id;

            let result = f.service.get_by_id(GetProductByIdQuery { id }).await;

            assert_eq!(result.unwrap().name, "Mouse");
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let result = fixture()
                .service
                .get_by_id(GetProductByIdQuery { id: 99 })
                .await;

            assert!(matches!(result, Err(DomainError::ProductNotFound(_))));
        }
    }

    mod replace {
        use super::*;

        #[tokio::test]
        async fn overwrites_all_fields_and_updates_timestamp() {
            let f = fixture();
            let id = f.mouse().await.id;
            let t1 = t0() + Duration::seconds(60);
            f.clock.advance(Duration::seconds(60));

            let result = f
                .service
                .replace(ReplaceProductCommand {
                    description: None,
                    category: "gaming".into(),
                    stock: 3,
                    active: false,
                    ..replacement(id, "SKU-1B", "Mouse Pro", "39.90")
                })
                .await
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

        #[tokio::test]
        async fn keeping_own_sku_is_allowed() {
            let f = fixture();
            let id = f.mouse().await.id;

            let result = f
                .service
                .replace(replacement(id, "SKU-1", "Mouse 2", "20.00"))
                .await;

            assert_eq!(result.unwrap().name, "Mouse 2");
        }

        #[tokio::test]
        async fn rejects_sku_of_another_product() {
            let f = fixture();
            f.mouse().await;
            let id = f.keyboard().await.id;

            let result = f
                .service
                .replace(replacement(id, "SKU-1", "Tastiera", "49.90"))
                .await;

            assert!(matches!(result, Err(DomainError::DuplicateSku(_))));
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let result = fixture()
                .service
                .replace(replacement(42, "X", "X", "1"))
                .await;

            assert!(matches!(result, Err(DomainError::ProductNotFound(_))));
        }

        #[tokio::test]
        async fn does_not_publish() {
            let f = fixture();
            let id = f.mouse().await.id;

            f.service
                .replace(replacement(id, "SKU-1", "Mouse 2", "20.00"))
                .await
                .unwrap();

            assert_eq!(f.publisher.created().len(), 1);
        }
    }

    mod patch {
        use super::*;

        #[tokio::test]
        async fn changes_only_provided_fields() {
            let f = fixture();
            let original = f.mouse().await;
            f.clock.advance(Duration::seconds(5));

            let result = f
                .service
                .patch(PatchProductCommand {
                    price: Some(decimal("14.90")),
                    active: Some(false),
                    ..empty_patch(original.id)
                })
                .await
                .unwrap();

            assert_eq!(result.sku, original.sku);
            assert_eq!(result.name, original.name);
            assert_eq!(result.stock, original.stock);
            assert_eq!(result.price, decimal("14.90"));
            assert!(!result.active);
            assert_eq!(result.updated_at, t0() + Duration::seconds(5));
        }

        #[tokio::test]
        async fn rejects_sku_of_another_product() {
            let f = fixture();
            f.mouse().await;
            let id = f.keyboard().await.id;

            let result = f
                .service
                .patch(PatchProductCommand {
                    sku: Some("SKU-1".into()),
                    ..empty_patch(id)
                })
                .await;

            assert!(matches!(result, Err(DomainError::DuplicateSku(_))));
        }
    }

    mod delete {
        use super::*;

        #[tokio::test]
        async fn removes_product() {
            let f = fixture();
            let id = f.mouse().await.id;

            f.service.delete(DeleteProductCommand { id }).await.unwrap();

            assert_eq!(f.repository.size(), 0);
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let result = fixture()
                .service
                .delete(DeleteProductCommand { id: 7 })
                .await;

            assert!(matches!(result, Err(DomainError::ProductNotFound(_))));
        }
    }

    mod search {
        use super::*;

        async fn seeded() -> Fixture {
            let f = fixture();
            for (sku, name, category, price, active) in [
                ("A-1", "Mouse ottico", "peripherals", "15.00", true),
                ("A-2", "Mouse wireless", "peripherals", "35.00", true),
                ("A-3", "Monitor 27", "displays", "299.00", true),
                ("A-4", "Mouse vintage", "peripherals", "5.00", false),
            ] {
                f.create_sample(sku, name, category, price, active).await;
            }
            f
        }

        fn unfiltered(
            page: i32,
            size: i32,
            sort_by: &str,
            direction: SortDirection,
        ) -> SearchProductsQuery {
            SearchProductsQuery {
                name: None,
                category: None,
                min_price: None,
                max_price: None,
                active: None,
                page,
                size,
                sort_by: Some(sort_by.into()),
                direction,
            }
        }

        #[tokio::test]
        async fn filters_by_name_category_price_and_active() {
            let f = seeded().await;

            let page = f
                .service
                .search(SearchProductsQuery {
                    name: Some("mouse".into()),
                    category: Some("PERIPHERALS".into()),
                    min_price: Some(decimal("10")),
                    max_price: Some(decimal("40")),
                    active: Some(true),
                    ..unfiltered(0, 20, "price", SortDirection::Desc)
                })
                .await
                .unwrap();

            assert_eq!(page.total_elements, 2);
            assert_eq!(page.content[0].sku, "A-2");
            assert_eq!(page.content[1].sku, "A-1");
        }

        #[tokio::test]
        async fn paginates() {
            let f = seeded().await;

            let page = f
                .service
                .search(unfiltered(1, 3, "sku", SortDirection::Asc))
                .await
                .unwrap();

            assert_eq!(page.total_elements, 4);
            assert_eq!(page.total_pages(), 2);
            assert_eq!(page.content[0].sku, "A-4");
        }

        #[tokio::test]
        async fn stream_emits_all_matching_items_in_order_ignoring_pagination() {
            let f = seeded().await;

            let items: Vec<ProductResult> = f
                .service
                .stream(SearchProductsQuery {
                    category: Some("peripherals".into()),
                    ..unfiltered(0, 1, "price", SortDirection::Asc)
                })
                .try_collect()
                .await
                .unwrap();

            let skus: Vec<_> = items.iter().map(|p| p.sku.as_str()).collect();
            assert_eq!(skus, ["A-4", "A-1", "A-2"]);
        }
    }
}

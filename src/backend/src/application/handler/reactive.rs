//! Handler reattivi: stessi casi d'uso, risultati asincroni.

use std::sync::Arc;

use async_trait::async_trait;

use crate::application::clock::Clock;
use crate::application::command::product::ImportProductCommand;
use crate::application::mapper::product as mapper;
use crate::application::port::inbound::reactive::ReactiveImportProductUseCase;
use crate::application::port::outbound::reactive::{
    ReactiveProductEventPublisher, ReactiveProductTransactions,
};
use crate::domain::exception::DomainError;

/// Versione reattiva di `ProductImportedHandler`: idempotente sullo SKU, pubblica dopo il commit.
pub struct ReactiveProductImportedHandler {
    transactions: Arc<dyn ReactiveProductTransactions>,
    publisher: Arc<dyn ReactiveProductEventPublisher>,
    clock: Arc<dyn Clock>,
}

impl ReactiveProductImportedHandler {
    pub fn new(
        transactions: Arc<dyn ReactiveProductTransactions>,
        publisher: Arc<dyn ReactiveProductEventPublisher>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            transactions,
            publisher,
            clock,
        }
    }
}

#[async_trait]
impl ReactiveImportProductUseCase for ReactiveProductImportedHandler {
    async fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError> {
        let event_id = command.source_event_id;
        let transaction = self.transactions.begin().await?;
        if transaction.products().exists_by_sku(&command.sku).await? {
            transaction.commit().await?;
            tracing::info!(sku = command.sku, %event_id, "Prodotto gia' presente, evento ignorato");
            return Ok(());
        }
        let product = mapper::imported_to_new_product(command, self.clock.now());
        let saved = transaction.products().save(&product).await?;
        transaction.commit().await?;
        self.publisher.publish_created(&saved).await;
        tracing::info!(id = saved.id, sku = saved.sku, %event_id, "Prodotto creato dall'evento");
        Ok(())
    }
}

/// Porting di `ReactiveProductImportedHandlerTest`.
#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use uuid::Uuid;

    use super::*;
    use crate::application::testing::MutableClock;
    use crate::application::testing::reactive_product::{
        EventLog, InMemoryReactiveProductRepository, RecordingReactiveProductEventPublisher,
        RecordingReactiveTransactions,
    };

    struct Fixture {
        events: EventLog,
        repository: InMemoryReactiveProductRepository,
        publisher: Arc<RecordingReactiveProductEventPublisher>,
        handler: ReactiveProductImportedHandler,
    }

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn fixture() -> Fixture {
        let events = EventLog::default();
        let repository = InMemoryReactiveProductRepository::default();
        let publisher = Arc::new(RecordingReactiveProductEventPublisher::new(events.clone()));
        let handler = ReactiveProductImportedHandler::new(
            Arc::new(RecordingReactiveTransactions {
                repository: repository.clone(),
                events: events.clone(),
            }),
            publisher.clone(),
            Arc::new(MutableClock::new(t0())),
        );
        Fixture {
            events,
            repository,
            publisher,
            handler,
        }
    }

    async fn handle(fixture: &Fixture, sku: &str, name: &str) {
        let command = ImportProductCommand {
            source_event_id: Uuid::new_v4(),
            sku: sku.into(),
            name: name.into(),
            description: Some("desc".into()),
            category: "peripherals".into(),
            price: "19.90".parse().unwrap(),
            stock: 7,
            active: true,
        };
        fixture.handler.handle(command).await.unwrap();
    }

    #[tokio::test]
    async fn saves_product_and_publishes_after_commit() {
        let f = fixture();

        handle(&f, "SKU-1", "Mouse").await;

        assert_eq!(f.repository.size(), 1);
        assert_eq!(f.events.entries(), ["commit", "publish:SKU-1"]);
        assert_eq!(f.publisher.created()[0].created_at, t0());
    }

    #[tokio::test]
    async fn existing_sku_is_ignored_without_saving_or_publishing() {
        let f = fixture();
        handle(&f, "SKU-1", "Mouse").await;
        f.events.clear();

        handle(&f, "SKU-1", "Altro nome").await;

        assert_eq!(f.repository.size(), 1);
        assert_eq!(f.events.entries(), ["commit"]);
        assert_eq!(f.publisher.created().len(), 1);
    }
}

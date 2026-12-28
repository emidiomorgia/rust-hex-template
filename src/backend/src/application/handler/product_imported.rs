use std::sync::Arc;

use crate::application::clock::Clock;
use crate::application::command::product::ImportProductCommand;
use crate::application::mapper::product as mapper;
use crate::application::port::inbound::ImportProductUseCase;
use crate::application::port::outbound::{ProductEventPublisher, ProductTransactions};
use crate::domain::exception::DomainError;

/// Handler dell'integration event "prodotto importato".
///
/// Come gli application service dipende solo da port e modello: si prova senza Kafka e senza database.
pub struct ProductImportedHandler {
    transactions: Arc<dyn ProductTransactions>,
    publisher: Arc<dyn ProductEventPublisher>,
    clock: Arc<dyn Clock>,
}

impl ProductImportedHandler {
    pub fn new(
        transactions: Arc<dyn ProductTransactions>,
        publisher: Arc<dyn ProductEventPublisher>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            transactions,
            publisher,
            clock,
        }
    }
}

impl ImportProductUseCase for ProductImportedHandler {
    fn handle(&self, command: ImportProductCommand) -> Result<(), DomainError> {
        let event_id = command.source_event_id;
        let transaction = self.transactions.begin()?;
        let products = transaction.products();
        // Kafka consegna almeno una volta: uno SKU gia' presente non e' un errore, il messaggio si scarta
        if products.exists_by_sku(&command.sku)? {
            transaction.commit()?;
            tracing::info!(sku = command.sku, %event_id, "Prodotto gia' presente, evento ignorato");
            return Ok(());
        }
        let saved = products.save(&mapper::imported_to_new_product(command, self.clock.now()))?;
        self.publisher
            .publish_created(&saved, Some(transaction.synchronizations()));
        transaction.commit()?;
        tracing::info!(id = saved.id, sku = saved.sku, %event_id, "Prodotto creato dall'evento");
        Ok(())
    }
}

/// Porting di `ProductImportedHandlerTest`.
#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;
    use chrono::{DateTime, Utc};
    use uuid::Uuid;

    use super::*;
    use crate::application::pagination::{PageRequest, SortDirection};
    use crate::application::port::outbound::{ProductRepository, ProductSearchCriteria};
    use crate::application::testing::MutableClock;
    use crate::application::testing::product::{
        InMemoryProductRepository, InMemoryProductTransactions, RecordingProductEventPublisher,
    };
    use crate::domain::model::Product;

    struct Fixture {
        repository: InMemoryProductRepository,
        publisher: Arc<RecordingProductEventPublisher>,
        handler: ProductImportedHandler,
    }

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn fixture() -> Fixture {
        let repository = InMemoryProductRepository::default();
        let publisher = Arc::new(RecordingProductEventPublisher::default());
        let handler = ProductImportedHandler::new(
            Arc::new(InMemoryProductTransactions(repository.clone())),
            publisher.clone(),
            Arc::new(MutableClock::new(t0())),
        );
        Fixture {
            repository,
            publisher,
            handler,
        }
    }

    fn command(sku: &str, name: &str) -> ImportProductCommand {
        ImportProductCommand {
            source_event_id: Uuid::new_v4(),
            sku: sku.into(),
            name: name.into(),
            description: Some("desc".into()),
            category: "peripherals".into(),
            price: "19.90".parse().unwrap(),
            stock: 7,
            active: true,
        }
    }

    fn only_product(repository: &InMemoryProductRepository) -> Product {
        let request = PageRequest::new(0, 10, Some("id".into()), SortDirection::Asc).unwrap();
        let mut page = repository
            .search(&ProductSearchCriteria::default(), &request)
            .unwrap();
        assert_eq!(page.content.len(), 1);
        page.content.remove(0)
    }

    #[test]
    fn saves_product_mapped_from_command() {
        let f = fixture();

        f.handler.handle(command("SKU-1", "Mouse")).unwrap();

        let saved = only_product(&f.repository);
        assert!(saved.id.is_some());
        assert_eq!(saved.sku, "SKU-1");
        assert_eq!(saved.name, "Mouse");
        assert_eq!(saved.category, "peripherals");
        assert_eq!(saved.price, "19.90".parse::<BigDecimal>().unwrap());
        assert_eq!(saved.stock, 7);
        assert!(saved.active);
        assert_eq!(saved.created_at, t0());
        assert_eq!(saved.updated_at, t0());
    }

    #[test]
    fn publishes_created_event_for_persisted_product() {
        let f = fixture();

        f.handler.handle(command("SKU-1", "Mouse")).unwrap();

        let created = f.publisher.created();
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].id, only_product(&f.repository).id);
    }

    #[test]
    fn existing_sku_is_ignored_without_saving_or_publishing() {
        let f = fixture();
        f.handler.handle(command("SKU-1", "Mouse")).unwrap();

        f.handler.handle(command("SKU-1", "Altro nome")).unwrap();

        assert_eq!(f.repository.size(), 1);
        assert_eq!(only_product(&f.repository).name, "Mouse");
        assert_eq!(f.publisher.created().len(), 1);
    }
}

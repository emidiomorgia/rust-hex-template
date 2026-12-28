use std::sync::Arc;

use uuid::Uuid;

use super::emitter::{Emitter, send_after_commit};
use super::message::{ProductCreatedData, to_message};
use crate::application::clock::Clock;
use crate::application::port::outbound::{ProductEventPublisher, TransactionSynchronizations};
use crate::domain::model::Product;

pub const PRODUCT_CREATED_TOPIC: &str = "catalog.product-created.v1";

/// Implementa `ProductEventPublisher`: invio diretto dopo il commit, subito se non c'e' una transazione.
///
/// Limite noto (niente outbox): se il broker non e' raggiungibile dopo il commit l'evento si perde e resta solo
/// il log dell'errore.
pub struct KafkaProductEventPublisher {
    emitter: Arc<dyn Emitter<ProductCreatedData>>,
    clock: Arc<dyn Clock>,
}

impl KafkaProductEventPublisher {
    pub fn new(emitter: Arc<dyn Emitter<ProductCreatedData>>, clock: Arc<dyn Clock>) -> Self {
        Self { emitter, clock }
    }
}

impl ProductEventPublisher for KafkaProductEventPublisher {
    fn publish_created(
        &self,
        product: &Product,
        transaction: Option<&dyn TransactionSynchronizations>,
    ) {
        let message = to_message(product, Uuid::new_v4(), self.clock.now());
        // Chiave = SKU: gli eventi dello stesso prodotto restano ordinati nella stessa partizione
        let key = message.data.sku.clone();
        match transaction {
            Some(transaction) => send_after_commit(&self.emitter, key, message, transaction),
            None => self.emitter.send(key, message),
        }
    }
}

/// Porting di `KafkaProductEventPublisherUnitTest`.
#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::{DateTime, Utc};

    use super::super::emitter::MockEmitter;
    use super::super::message::{PRODUCT_CREATED, ProductCreatedMessage};
    use super::*;
    use crate::application::port::outbound::{TransactionCallback, TransactionOutcome};
    use crate::application::testing::MutableClock;

    /// Registro delle azioni, al posto di `TransactionSynchronizationRegistry`.
    #[derive(Default)]
    struct Registry(Mutex<Vec<TransactionCallback>>);

    impl TransactionSynchronizations for Registry {
        fn register(&self, callback: TransactionCallback) {
            self.0.lock().unwrap().push(callback);
        }
    }

    impl Registry {
        fn complete(&self, outcome: TransactionOutcome) {
            let mut callbacks = std::mem::take(&mut *self.0.lock().unwrap());
            assert_eq!(callbacks.len(), 1);
            callbacks.remove(0)(outcome);
        }
    }

    type Sent = Arc<Mutex<Vec<(String, ProductCreatedMessage)>>>;

    fn now() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn publisher() -> (KafkaProductEventPublisher, Sent) {
        let sent = Sent::default();
        let recorded = sent.clone();
        let mut emitter = MockEmitter::new();
        emitter
            .expect_send()
            .returning(move |key, message| recorded.lock().unwrap().push((key, message)));
        let clock = Arc::new(MutableClock::new(now()));
        (
            KafkaProductEventPublisher::new(Arc::new(emitter), clock),
            sent,
        )
    }

    fn product() -> Product {
        Product {
            id: Some(1),
            sku: "SKU-1".into(),
            name: "Mouse".into(),
            description: None,
            category: "peripherals".into(),
            price: 10.into(),
            stock: 1,
            active: true,
            created_at: now(),
            updated_at: now(),
        }
    }

    fn only_sent(sent: &Sent) -> (String, ProductCreatedMessage) {
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        sent[0].clone()
    }

    #[test]
    fn sends_only_after_commit_when_transaction_is_active() {
        let (publisher, sent) = publisher();
        let transaction = Registry::default();

        publisher.publish_created(&product(), Some(&transaction));
        assert!(sent.lock().unwrap().is_empty());

        transaction.complete(TransactionOutcome::Committed);
        assert_eq!(only_sent(&sent).1.data.sku, "SKU-1");
    }

    #[test]
    fn does_not_send_on_rollback() {
        let (publisher, sent) = publisher();
        let transaction = Registry::default();

        publisher.publish_created(&product(), Some(&transaction));
        transaction.complete(TransactionOutcome::RolledBack);

        assert!(sent.lock().unwrap().is_empty());
    }

    #[test]
    fn sends_immediately_without_transaction() {
        let (publisher, sent) = publisher();

        publisher.publish_created(&product(), None);

        let (_, message) = only_sent(&sent);
        assert_eq!(message.event_type, PRODUCT_CREATED);
        assert_eq!(message.occurred_at, now());
        assert!(!message.event_id.is_nil());
        assert_eq!(message.data.id, Some(1));
    }

    #[test]
    fn uses_sku_as_record_key() {
        let (publisher, sent) = publisher();

        publisher.publish_created(&product(), None);

        assert_eq!(only_sent(&sent).0, "SKU-1");
    }
}

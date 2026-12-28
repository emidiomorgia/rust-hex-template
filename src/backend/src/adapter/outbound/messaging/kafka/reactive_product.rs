use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use super::emitter::{ReactiveEmitter, log_lost_event};
use super::message::{ProductCreatedData, to_message};
use crate::application::clock::Clock;
use crate::application::port::outbound::reactive::ReactiveProductEventPublisher;
use crate::domain::model::Product;

pub const PRODUCT_CREATED_TOPIC: &str = "catalog.product-created.reactive.v1";

/// Versione reattiva di `KafkaProductEventPublisher`: il service la chiama a commit avvenuto e la risposta HTTP
/// attende la conferma di Kafka. Un invio fallito resta nel log: il prodotto e' gia' salvato e far fallire la
/// richiesta sarebbe fuorviante.
pub struct ReactiveKafkaProductEventPublisher {
    emitter: Arc<dyn ReactiveEmitter<ProductCreatedData>>,
    clock: Arc<dyn Clock>,
}

impl ReactiveKafkaProductEventPublisher {
    pub fn new(
        emitter: Arc<dyn ReactiveEmitter<ProductCreatedData>>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { emitter, clock }
    }
}

#[async_trait]
impl ReactiveProductEventPublisher for ReactiveKafkaProductEventPublisher {
    async fn publish_created(&self, product: &Product) {
        let message = to_message(product, Uuid::new_v4(), self.clock.now());
        let (event_type, event_id) = (message.event_type, message.event_id);
        if let Err(error) = self.emitter.send(product.sku.clone(), message).await {
            log_lost_event(event_type, event_id, &product.sku, &error);
        }
    }
}

/// Porting di `ReactiveKafkaProductEventPublisherUnitTest`.
#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use chrono::{DateTime, Utc};

    use super::super::emitter::MockReactiveEmitter;
    use super::super::message::{PRODUCT_CREATED, ProductCreatedMessage};
    use super::*;
    use crate::application::testing::MutableClock;

    fn now() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn publisher(
        emitter: impl ReactiveEmitter<ProductCreatedData> + 'static,
    ) -> ReactiveKafkaProductEventPublisher {
        let clock = Arc::new(MutableClock::new(now()));
        ReactiveKafkaProductEventPublisher::new(Arc::new(emitter), clock)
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

    /// Emitter la cui conferma arriva solo dopo una sospensione, come quella del broker.
    #[derive(Default)]
    struct SlowBroker {
        acked: Arc<AtomicBool>,
        sent: Arc<Mutex<Vec<(String, ProductCreatedMessage)>>>,
    }

    #[async_trait]
    impl ReactiveEmitter<ProductCreatedData> for SlowBroker {
        async fn send(
            &self,
            key: String,
            message: ProductCreatedMessage,
        ) -> Result<(), crate::domain::exception::BoxError> {
            self.sent.lock().unwrap().push((key, message));
            tokio::task::yield_now().await;
            self.acked.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn sends_message_keyed_by_sku_and_completes_on_ack() {
        let broker = SlowBroker::default();
        let (acked, sent) = (broker.acked.clone(), broker.sent.clone());

        publisher(broker).publish_created(&product()).await;

        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        let (key, message) = &sent[0];
        assert_eq!(message.event_type, PRODUCT_CREATED);
        assert_eq!(message.occurred_at, now());
        assert_eq!(message.data.id, Some(1));
        assert_eq!(key, "SKU-1");
        assert!(acked.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn is_lazy_until_subscription() {
        let broker = SlowBroker::default();
        let acked = broker.acked.clone();
        let sent = broker.sent.clone();
        let publisher = publisher(broker);
        let product = product();

        let pending = publisher.publish_created(&product);
        assert!(sent.lock().unwrap().is_empty());

        pending.await;
        assert!(acked.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn broker_failure_is_logged_and_recovered() {
        let mut emitter = MockReactiveEmitter::new();
        emitter
            .expect_send()
            .times(1)
            .returning(|_, _| Err("broker down".into()));

        publisher(emitter).publish_created(&product()).await;
    }
}

use std::sync::Arc;
use std::time::Duration;

use futures::future::join_all;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::adapter::inbound::messaging::kafka::channel::Stopped;
use crate::adapter::inbound::messaging::kafka::product_imported::{
    PRODUCT_IMPORTED_CHANNEL, ProductImportedConsumer,
};
use crate::adapter::inbound::messaging::kafka::reactive::{
    PRODUCT_IMPORTED_REACTIVE_CHANNEL, ReactiveProductImportedConsumer,
};
use crate::adapter::outbound::messaging::kafka::emitter::KafkaEmitter;
use crate::adapter::outbound::messaging::kafka::producer::KafkaProducer;
use crate::adapter::outbound::messaging::kafka::product::{self, KafkaProductEventPublisher};
use crate::adapter::outbound::messaging::kafka::reactive_product::{
    self, ReactiveKafkaProductEventPublisher,
};
use crate::adapter::outbound::messaging::kafka::reservation::{
    KafkaReservationIntegrationEventPublisher, STOCK_RESERVATION_TOPIC,
};
use crate::adapter::outbound::persistence::postgres::diesel::PgPool;
use crate::adapter::outbound::persistence::postgres::diesel::product::DieselProductTransactions;
use crate::adapter::outbound::persistence::postgres::sqlx::product::SqlxProductTransactions;
use crate::application::clock::Clock;
use crate::application::handler::ProductImportedHandler;
use crate::application::handler::reactive::ReactiveProductImportedHandler;
use crate::application::port::outbound::ProductEventPublisher;
use crate::application::port::outbound::reactive::ReactiveProductEventPublisher;
use crate::application::reservation::port::ReservationIntegrationEventPublisher;
use crate::domain::exception::BoxError;

/// Oltre questo tempo l'applicazione si ferma comunque: i messaggi non confermati saranno riconsegnati.
const STOP_TIMEOUT: Duration = Duration::from_secs(20);

pub fn product_publisher(
    producer: &KafkaProducer,
    clock: Arc<dyn Clock>,
) -> Arc<dyn ProductEventPublisher> {
    let emitter = KafkaEmitter::new(producer.clone(), product::PRODUCT_CREATED_TOPIC);
    Arc::new(KafkaProductEventPublisher::new(Arc::new(emitter), clock))
}

pub fn reactive_product_publisher(
    producer: &KafkaProducer,
    clock: Arc<dyn Clock>,
) -> Arc<dyn ReactiveProductEventPublisher> {
    let emitter = KafkaEmitter::new(producer.clone(), reactive_product::PRODUCT_CREATED_TOPIC);
    Arc::new(ReactiveKafkaProductEventPublisher::new(
        Arc::new(emitter),
        clock,
    ))
}

pub fn reservation_publisher(
    producer: &KafkaProducer,
) -> Arc<dyn ReservationIntegrationEventPublisher> {
    let emitter = KafkaEmitter::new(producer.clone(), STOCK_RESERVATION_TOPIC);
    Arc::new(KafkaReservationIntegrationEventPublisher::new(Arc::new(
        emitter,
    )))
}

/// Consumer di `ProductImported` dei due stack, composti ma non ancora avviati.
pub struct ProductImports {
    bootstrap_servers: String,
    producer: KafkaProducer,
    blocking: Arc<ProductImportedConsumer>,
    reactive: Arc<ReactiveProductImportedConsumer>,
}

impl ProductImports {
    pub fn new(
        bootstrap_servers: String,
        producer: KafkaProducer,
        blocking_pool: PgPool,
        reactive_pool: sqlx::PgPool,
        publisher: Arc<dyn ProductEventPublisher>,
        reactive_publisher: Arc<dyn ReactiveProductEventPublisher>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let handler = ProductImportedHandler::new(
            Arc::new(DieselProductTransactions::new(blocking_pool)),
            publisher,
            clock.clone(),
        );
        let reactive_handler = ReactiveProductImportedHandler::new(
            Arc::new(SqlxProductTransactions::new(reactive_pool)),
            reactive_publisher,
            clock,
        );
        Self {
            bootstrap_servers,
            producer,
            blocking: Arc::new(ProductImportedConsumer::new(Arc::new(handler))),
            reactive: Arc::new(ReactiveProductImportedConsumer::new(Arc::new(
                reactive_handler,
            ))),
        }
    }

    /// Avvia i consumer, che si fermano quando `stop` viene annullato.
    pub fn start(self, stop: &CancellationToken) -> Result<RunningConsumers, BoxError> {
        let dead_letters = Arc::new(self.producer.clone());
        let blocking = PRODUCT_IMPORTED_CHANNEL.start_blocking(
            &PRODUCT_IMPORTED_CHANNEL.client_config(&self.bootstrap_servers),
            self.blocking,
            dead_letters.clone(),
            stop.clone(),
        )?;
        let reactive = PRODUCT_IMPORTED_REACTIVE_CHANNEL.start_reactive(
            &PRODUCT_IMPORTED_REACTIVE_CHANNEL.client_config(&self.bootstrap_servers),
            self.reactive,
            dead_letters,
            stop.clone(),
        )?;
        Ok(RunningConsumers {
            producer: self.producer,
            stopped: vec![blocking, reactive],
        })
    }
}

pub struct RunningConsumers {
    producer: KafkaProducer,
    stopped: Vec<Stopped>,
}

impl RunningConsumers {
    /// Attende la fine dei consumer, poi quella degli invii in corso, compresi gli eventi che hanno pubblicato.
    pub async fn wait_until_stopped(self) {
        if timeout(STOP_TIMEOUT, join_all(self.stopped)).await.is_err() {
            tracing::error!("I consumer Kafka non si sono fermati in tempo");
        }
        if let Err(error) = self.producer.flush().await {
            tracing::error!(%error, "Invii Kafka non completati prima dell'arresto");
        }
    }
}

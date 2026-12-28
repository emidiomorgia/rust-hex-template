use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, Method, header};
use axum::middleware;
use diesel::r2d2::{ConnectionManager, Pool};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tokio::task;
use tokio_util::sync::CancellationToken;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::adapter::inbound::health::{self, ReadinessCheck};
use crate::adapter::inbound::rest::error::render_errors;
use crate::adapter::outbound::messaging::kafka::producer::{KafkaProducer, KafkaReadiness};
use crate::adapter::outbound::persistence::mongo::{self, MongoReadiness};
use crate::adapter::outbound::persistence::postgres::diesel::{PgPool, run_migrations};
use crate::adapter::outbound::persistence::postgres::sqlx::PostgresReadiness;
use crate::application::clock::Clock;
use crate::config::openapi::ApiDoc;
use crate::config::wiring;
use crate::config::wiring::messaging::ProductImports;
use crate::config::{Settings, SystemClock};
use crate::domain::exception::BoxError;

const DB_POOL_SIZE: u32 = 20;

/// Applicazione composta: tutte le dipendenze sono create qui e passate ai costruttori.
pub struct App {
    router: Router,
    product_imports: ProductImports,
    shutdown: CancellationToken,
}

impl App {
    /// Collega le dipendenze esterne, applica le migrazioni e compone gli adapter.
    pub async fn start(settings: &Settings) -> Result<Self, BoxError> {
        let shutdown = CancellationToken::new();
        let blocking_pool = blocking_pool(settings.database_url.clone()).await?;
        let reactive_pool = PgPoolOptions::new()
            .max_connections(DB_POOL_SIZE)
            .connect(&settings.database_url)
            .await?;

        let mongo_url = settings.mongo_url.clone();
        let blocking_mongo = task::spawn_blocking(move || {
            mongodb::sync::Client::with_uri_str(mongo_url).map(|c| c.database(mongo::DATABASE))
        })
        .await??;
        let reactive_mongo = mongodb::Client::with_uri_str(&settings.mongo_url)
            .await?
            .database(mongo::DATABASE);

        let producer = KafkaProducer::connect(&settings.kafka_bootstrap_servers)?;

        let readiness: Vec<Arc<dyn ReadinessCheck>> = vec![
            Arc::new(PostgresReadiness(reactive_pool.clone())),
            Arc::new(MongoReadiness(reactive_mongo.clone())),
            Arc::new(KafkaReadiness(producer.clone())),
        ];

        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let supplier_clock = clock.clone();
        let suppliers = task::spawn_blocking(move || {
            wiring::supplier::blocking(blocking_mongo, supplier_clock)
        })
        .await??;
        let product_publisher = wiring::messaging::product_publisher(&producer, clock.clone());
        let reactive_product_publisher =
            wiring::messaging::reactive_product_publisher(&producer, clock.clone());
        let reservation_publisher = wiring::messaging::reservation_publisher(&producer);
        let product_imports = ProductImports::new(
            settings.kafka_bootstrap_servers.clone(),
            producer,
            blocking_pool.clone(),
            reactive_pool.clone(),
            product_publisher.clone(),
            reactive_product_publisher.clone(),
            clock.clone(),
        );
        let products =
            wiring::product::blocking(blocking_pool.clone(), product_publisher, clock.clone());
        let reactive_products = wiring::reactive_product::reactive(
            reactive_pool.clone(),
            reactive_product_publisher,
            clock.clone(),
        );
        let reactive_suppliers = wiring::reactive_supplier::reactive(reactive_mongo, clock.clone());
        let reservations = wiring::reservation::routes(
            blocking_pool.clone(),
            reservation_publisher,
            clock,
            settings.max_customer_share.clone(),
        )?;
        let insights =
            wiring::insights::routes(blocking_pool, reactive_pool, settings.insights_timeout)?;

        let api = OpenApiRouter::with_openapi(ApiDoc::openapi())
            .merge(products)
            .merge(reactive_products)
            .merge(suppliers)
            .merge(reactive_suppliers)
            .merge(insights)
            .merge(reservations);
        let (api, document) = api.split_for_parts();
        let router = api
            .layer(middleware::from_fn(render_errors))
            .merge(health::router(readiness))
            .merge(SwaggerUi::new("/swagger-ui").url("/openapi.json", document))
            .layer(cors(&settings.cors_origins)?)
            .layer(TraceLayer::new_for_http());
        Ok(Self {
            router,
            product_imports,
            shutdown,
        })
    }

    /// Token da annullare per avviare l'arresto ordinato.
    pub fn shutdown_token(&self) -> CancellationToken {
        self.shutdown.clone()
    }

    /// Serve le richieste e consuma i messaggi fino all'annullamento del token, poi completa il lavoro in corso.
    pub async fn serve(self, listener: TcpListener) -> Result<(), BoxError> {
        let consumers = self.product_imports.start(&self.shutdown)?;
        let served = axum::serve(listener, self.router)
            .with_graceful_shutdown(self.shutdown.clone().cancelled_owned())
            .await;
        // Anche se il server termina per un errore i consumer devono fermarsi
        self.shutdown.cancel();
        consumers.wait_until_stopped().await;
        Ok(served?)
    }
}

/// Pool JDBC-like dello stack bloccante; le migrazioni girano qui, come Flyway su JDBC.
async fn blocking_pool(database_url: String) -> Result<PgPool, BoxError> {
    task::spawn_blocking(move || {
        let pool = Pool::builder()
            .max_size(DB_POOL_SIZE)
            .min_idle(Some(2))
            .build(ConnectionManager::new(database_url))?;
        run_migrations(&pool)?;
        Ok(pool)
    })
    .await?
}

fn cors(origins: &[String]) -> Result<CorsLayer, BoxError> {
    let origins = origins
        .iter()
        .map(|origin| origin.parse::<HeaderValue>())
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE, header::ACCEPT])
        .expose_headers([header::LOCATION]))
}

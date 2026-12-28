use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::reactive::product;
use crate::adapter::outbound::persistence::postgres::sqlx::product::{
    SqlxProductRepository, SqlxProductTransactions,
};
use crate::application::clock::Clock;
use crate::application::port::outbound::reactive::ReactiveProductEventPublisher;
use crate::application::service::reactive::product::ReactiveProductApplicationService;

/// Stack reattivo: `/api/v1/reactive/products`.
pub fn reactive(
    pool: sqlx::PgPool,
    publisher: Arc<dyn ReactiveProductEventPublisher>,
    clock: Arc<dyn Clock>,
) -> OpenApiRouter {
    let service = ReactiveProductApplicationService::new(
        Arc::new(SqlxProductRepository::new(pool.clone())),
        Arc::new(SqlxProductTransactions::new(pool)),
        publisher,
        clock,
    );
    product::router(Arc::new(service))
}

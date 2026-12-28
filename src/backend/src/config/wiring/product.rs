use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::product::resource;
use crate::adapter::outbound::persistence::postgres::diesel::product::{
    DieselProductRepository, DieselProductTransactions,
};
use crate::adapter::outbound::persistence::postgres::diesel::{ConnectionSource, PgPool};
use crate::application::clock::Clock;
use crate::application::port::outbound::ProductEventPublisher;
use crate::application::service::product::ProductApplicationService;

/// Stack bloccante: `/api/v1/products`.
pub fn blocking(
    pool: PgPool,
    publisher: Arc<dyn ProductEventPublisher>,
    clock: Arc<dyn Clock>,
) -> OpenApiRouter {
    let service = ProductApplicationService::new(
        Arc::new(DieselProductRepository::new(ConnectionSource::Pool(
            pool.clone(),
        ))),
        Arc::new(DieselProductTransactions::new(pool)),
        publisher,
        clock,
    );
    resource::router(Arc::new(service))
}

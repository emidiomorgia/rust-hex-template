use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::reactive::supplier;
use crate::adapter::outbound::persistence::mongo::reactive_supplier::ReactiveSupplierPersistenceAdapter;
use crate::application::clock::Clock;
use crate::application::service::reactive::supplier::ReactiveSupplierApplicationService;

/// Stack reattivo: `/api/v1/reactive/suppliers`. Gli indici li crea gia' lo stack bloccante.
pub fn reactive(database: mongodb::Database, clock: Arc<dyn Clock>) -> OpenApiRouter {
    let repository = Arc::new(ReactiveSupplierPersistenceAdapter::new(&database));
    let service = Arc::new(ReactiveSupplierApplicationService::new(repository, clock));
    supplier::router(service)
}

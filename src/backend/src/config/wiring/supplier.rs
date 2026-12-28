use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::supplier::resource;
use crate::adapter::outbound::persistence::mongo::supplier::SupplierPersistenceAdapter;
use crate::application::clock::Clock;
use crate::application::service::supplier::SupplierApplicationService;
use crate::domain::exception::BoxError;

/// Stack bloccante: `/api/v1/suppliers`. Crea anche gli indici, quindi va chiamata da un thread bloccante.
pub fn blocking(
    database: mongodb::sync::Database,
    clock: Arc<dyn Clock>,
) -> Result<OpenApiRouter, BoxError> {
    SupplierPersistenceAdapter::create_indexes(&database)?;
    let repository = Arc::new(SupplierPersistenceAdapter::new(&database));
    let service = Arc::new(SupplierApplicationService::new(repository, clock));
    Ok(resource::router(service))
}

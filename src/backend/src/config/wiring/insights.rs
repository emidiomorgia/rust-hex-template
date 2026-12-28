use std::sync::Arc;
use std::time::Duration;

use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::{insights, reactive};
use crate::adapter::outbound::persistence::postgres::diesel::statistics::DieselCategoryStatisticsReader;
use crate::adapter::outbound::persistence::postgres::diesel::{ConnectionSource, PgPool};
use crate::adapter::outbound::persistence::postgres::sqlx::statistics::SqlxCategoryStatisticsReader;
use crate::application::service::insights::CategoryInsightsApplicationService;
use crate::application::service::reactive::insights::ReactiveCategoryInsightsApplicationService;
use crate::application::simulation::MonteCarloDemandSimulator;
use crate::config::executor::FixedThreadPool;
use crate::domain::exception::BoxError;

/// Entrambi gli stack: `/api/v1/category-insights` e `/api/v1/reactive/category-insights`.
/// Il pool CPU e' uno solo: due pool grandi quanto i core si contenderebbero gli stessi core.
pub fn routes(
    blocking_pool: PgPool,
    reactive_pool: sqlx::PgPool,
    timeout: Duration,
) -> Result<OpenApiRouter, BoxError> {
    let connections = usize::try_from(blocking_pool.max_size())?;
    let db_executor = Arc::new(FixedThreadPool::new("db-worker-", connections)?);
    let cpu_executor = Arc::new(FixedThreadPool::new("cpu-worker-", 0)?);
    let simulator = Arc::new(MonteCarloDemandSimulator);

    let reader = DieselCategoryStatisticsReader(ConnectionSource::Pool(blocking_pool));
    let blocking = CategoryInsightsApplicationService::new(
        Arc::new(reader),
        simulator.clone(),
        db_executor,
        cpu_executor.clone(),
        timeout,
    );
    let reactive = ReactiveCategoryInsightsApplicationService::new(
        Arc::new(SqlxCategoryStatisticsReader(reactive_pool)),
        simulator,
        cpu_executor,
        timeout,
    );
    Ok(insights::resource::router(Arc::new(blocking))
        .merge(reactive::insights::router(Arc::new(reactive))))
}

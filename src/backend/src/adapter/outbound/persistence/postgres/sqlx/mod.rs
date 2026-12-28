//! Stack reattivo: SQLx, driver asincrono.

pub mod product;
pub mod statistics;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::adapter::inbound::health::ReadinessCheck;

/// Readiness del datasource.
pub struct PostgresReadiness(pub PgPool);

#[async_trait]
impl ReadinessCheck for PostgresReadiness {
    fn name(&self) -> &'static str {
        "Database connections health check"
    }

    async fn check(&self) -> Result<(), String> {
        sqlx::query("SELECT 1")
            .execute(&self.0)
            .await
            .map(drop)
            .map_err(|e| e.to_string())
    }
}

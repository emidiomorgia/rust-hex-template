use async_trait::async_trait;
use sqlx::PgPool;

use crate::adapter::outbound::persistence::postgres::statistics::{
    STATISTICS_SQL, StatisticsRow, category_param,
};
use crate::application::port::outbound::CategoryStatistics;
use crate::application::port::outbound::reactive::ReactiveCategoryStatisticsReader;
use crate::domain::exception::DomainError;

/// Stessa query dell'adapter bloccante; nessun thread resta in attesa del database.
pub struct SqlxCategoryStatisticsReader(pub PgPool);

#[async_trait]
impl ReactiveCategoryStatisticsReader for SqlxCategoryStatisticsReader {
    async fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError> {
        sqlx::query_as::<_, StatisticsRow>(STATISTICS_SQL)
            .bind(category_param(category))
            .fetch_one(&self.0)
            .await
            .map(Into::into)
            .map_err(DomainError::infrastructure)
    }
}

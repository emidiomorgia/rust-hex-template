use async_trait::async_trait;

use crate::application::port::outbound::CategoryStatistics;
use crate::domain::exception::DomainError;

/// Versione reattiva di `CategoryStatisticsReader`.
#[async_trait]
pub trait ReactiveCategoryStatisticsReader: Send + Sync {
    async fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError>;
}

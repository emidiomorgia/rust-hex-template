use async_trait::async_trait;

use crate::application::dto::insights::CategoryInsightsResult;
use crate::application::exception::ApplicationError;
use crate::application::query::insights::GetCategoryInsightsQuery;

/// Versione reattiva di `CategoryInsightsUseCase`.
#[async_trait]
pub trait ReactiveCategoryInsightsUseCase: Send + Sync {
    async fn get_insights(
        &self,
        query: GetCategoryInsightsQuery,
    ) -> Result<CategoryInsightsResult, ApplicationError>;
}

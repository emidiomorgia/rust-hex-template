use crate::application::dto::insights::CategoryInsightsResult;
use crate::application::exception::ApplicationError;
use crate::application::query::insights::GetCategoryInsightsQuery;

/// Port di ingresso del terzo use case: aggrega due operazioni indipendenti eseguite in parallelo
/// (statistiche dal database e simulazione CPU bound della domanda).
pub trait CategoryInsightsUseCase: Send + Sync {
    fn get_insights(
        &self,
        query: GetCategoryInsightsQuery,
    ) -> Result<CategoryInsightsResult, ApplicationError>;
}

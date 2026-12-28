//! Rotta di `/api/v1/category-insights`. L'endpoint e' bloccante: un thread dedicato attende i due task
//! paralleli. La concorrenza e' un dettaglio dell'application service, non del contratto HTTP.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::mapper;
use super::request::{GetCategoryInsightsRequest, SimulationsParam};
use super::response::CategoryInsightsResponse;
use crate::adapter::inbound::rest::blocking;
use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::validate;
use crate::adapter::inbound::rest::response::ErrorResponse;
use crate::application::port::inbound::CategoryInsightsUseCase;

pub fn router(use_case: Arc<dyn CategoryInsightsUseCase>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(get_insights))
        .with_state(use_case)
}

/// Insight di una categoria
///
/// Legge le statistiche dei prodotti dal database e, in parallelo, esegue una simulazione Monte Carlo della
/// domanda (CPU bound). Risponde quando entrambe sono terminate.
#[utoipa::path(
    get,
    path = "/api/v1/category-insights/{category}",
    tag = "Category insights",
    operation_id = "getCategoryInsights",
    params(
        ("category" = String, Path, description = "Categoria (case-insensitive)", max_length = 100, example = "peripherals"),
        SimulationsParam,
    ),
    responses(
        (status = 200, description = "Insight calcolati", body = CategoryInsightsResponse),
        (status = 400, description = "Parametri non validi"),
        (status = 503, description = "Calcolo non terminato entro il timeout", body = ErrorResponse),
    )
)]
async fn get_insights(
    State(use_case): State<Arc<dyn CategoryInsightsUseCase>>,
    request: GetCategoryInsightsRequest,
) -> Result<Json<CategoryInsightsResponse>, RestError> {
    validate(&request, "getInsights.request")?;
    let query = mapper::to_query(&request);
    let result = blocking::run(move || use_case.get_insights(query)).await?;
    Ok(Json(mapper::to_response(result)))
}

//! Rotta di `/api/v1/reactive/category-insights`: stesso contratto della versione bloccante, ma nessun thread
//! resta in attesa dei due rami paralleli. Solo il calcolo si sposta sul pool CPU, e lo fa l'application service.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::validate;
use crate::adapter::inbound::rest::insights::mapper;
use crate::adapter::inbound::rest::insights::request::{
    GetCategoryInsightsRequest, SimulationsParam,
};
use crate::adapter::inbound::rest::insights::response::CategoryInsightsResponse;
use crate::adapter::inbound::rest::response::ErrorResponse;
use crate::application::port::inbound::reactive::ReactiveCategoryInsightsUseCase;

pub fn router(use_case: Arc<dyn ReactiveCategoryInsightsUseCase>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(get_insights))
        .with_state(use_case)
}

/// Insight di una categoria (reattivo)
///
/// Query reattiva sulle statistiche e, in parallelo, simulazione Monte Carlo su un pool CPU.
/// Risponde quando entrambe sono terminate.
#[utoipa::path(
    get,
    path = "/api/v1/reactive/category-insights/{category}",
    tag = "Category insights (reactive)",
    operation_id = "getCategoryInsightsReactive",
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
    State(use_case): State<Arc<dyn ReactiveCategoryInsightsUseCase>>,
    request: GetCategoryInsightsRequest,
) -> Result<Json<CategoryInsightsResponse>, RestError> {
    validate(&request, "getInsights.request")?;
    let query = mapper::to_query(&request);
    let result = use_case.get_insights(query).await?;
    Ok(Json(mapper::to_response(result)))
}

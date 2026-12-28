//! Rotte di `/api/v1/products` (`ProductResource`).

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::blocking;
use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::{
    JsonBody, PathParam, QueryParams, validate, validate_body, validate_id_and_body,
    validate_positive_id,
};
use crate::adapter::inbound::rest::product::mapper;
use crate::adapter::inbound::rest::product::request::{
    CreateProductRequest, PatchProductRequest, ReplaceProductRequest, SearchProductsRequest,
};
use crate::adapter::inbound::rest::product::response::{ProductPageResponse, ProductResponse};
use crate::adapter::inbound::rest::response::{ErrorResponse, PagedResponse, created};
use crate::application::port::inbound::ProductUseCase;

type UseCase = State<Arc<dyn ProductUseCase>>;

pub fn router(use_case: Arc<dyn ProductUseCase>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(search, create))
        .routes(routes!(get_by_id, replace, patch, delete))
        .with_state(use_case)
}

/// Ricerca prodotti
///
/// Lista paginata con filtri opzionali in querystring.
#[utoipa::path(
    get,
    path = "/api/v1/products",
    tag = "Products",
    operation_id = "searchProducts",
    params(SearchProductsRequest),
    responses(
        (status = 200, description = "Pagina di prodotti", body = ProductPageResponse),
        (status = 400, description = "Parametri non validi"),
    )
)]
async fn search(
    State(use_case): UseCase,
    QueryParams(request): QueryParams<SearchProductsRequest>,
) -> Result<Json<PagedResponse<ProductResponse>>, RestError> {
    validate(&request, "search.request")?;
    let query = mapper::to_search_query(request)?;
    let page = blocking::run(move || use_case.search(query)).await?;
    Ok(Json(mapper::to_paged_response(page)))
}

/// Dettaglio prodotto
#[utoipa::path(
    get,
    path = "/api/v1/products/{id}",
    tag = "Products",
    operation_id = "getProduct",
    params(("id" = i64, Path, description = "Id del prodotto", example = 1)),
    responses(
        (status = 200, description = "Prodotto trovato", body = ProductResponse),
        (status = 404, description = "Prodotto inesistente", body = ErrorResponse),
    )
)]
async fn get_by_id(
    State(use_case): UseCase,
    PathParam(id): PathParam<i64>,
) -> Result<Json<ProductResponse>, RestError> {
    validate_positive_id(id, "getById")?;
    let query = mapper::to_get_query(id);
    let result = blocking::run(move || use_case.get_by_id(query)).await?;
    Ok(Json(mapper::to_response(result)))
}

/// Crea prodotto
#[utoipa::path(
    post,
    path = "/api/v1/products",
    tag = "Products",
    operation_id = "createProduct",
    request_body = CreateProductRequest,
    responses(
        (status = 201, description = "Prodotto creato; header Location valorizzato", body = ProductResponse),
        (status = 400, description = "Request non valida"),
        (status = 409, description = "SKU gia' esistente", body = ErrorResponse),
    )
)]
async fn create(
    State(use_case): UseCase,
    uri: Uri,
    headers: HeaderMap,
    JsonBody(request): JsonBody<CreateProductRequest>,
) -> Result<Response, RestError> {
    let request = validate_body(request, "create")?;
    let command = mapper::to_create_command(request)?;
    let result = blocking::run(move || use_case.create(command)).await?;
    Ok(created(
        &uri,
        &headers,
        result.id,
        mapper::to_response(result),
    ))
}

/// Sostituisce interamente un prodotto
#[utoipa::path(
    put,
    path = "/api/v1/products/{id}",
    tag = "Products",
    operation_id = "replaceProduct",
    params(("id" = i64, Path)),
    request_body = ReplaceProductRequest,
    responses(
        (status = 200, description = "Prodotto aggiornato", body = ProductResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Prodotto inesistente", body = ErrorResponse),
        (status = 409, description = "SKU gia' usato da un altro prodotto", body = ErrorResponse),
    )
)]
async fn replace(
    State(use_case): UseCase,
    PathParam(id): PathParam<i64>,
    JsonBody(request): JsonBody<ReplaceProductRequest>,
) -> Result<Json<ProductResponse>, RestError> {
    let request = validate_id_and_body(id, request, "replace")?;
    let command = mapper::to_replace_command(id, request)?;
    let result = blocking::run(move || use_case.replace(command)).await?;
    Ok(Json(mapper::to_response(result)))
}

/// Aggiorna parzialmente un prodotto
///
/// Solo i campi presenti e non null vengono modificati.
#[utoipa::path(
    patch,
    path = "/api/v1/products/{id}",
    tag = "Products",
    operation_id = "patchProduct",
    params(("id" = i64, Path)),
    request_body = PatchProductRequest,
    responses(
        (status = 200, description = "Prodotto aggiornato", body = ProductResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Prodotto inesistente", body = ErrorResponse),
        (status = 409, description = "SKU gia' usato da un altro prodotto", body = ErrorResponse),
    )
)]
async fn patch(
    State(use_case): UseCase,
    PathParam(id): PathParam<i64>,
    JsonBody(request): JsonBody<PatchProductRequest>,
) -> Result<Json<ProductResponse>, RestError> {
    let request = validate_id_and_body(id, request, "patch")?;
    let command = mapper::to_patch_command(id, request);
    let result = blocking::run(move || use_case.patch(command)).await?;
    Ok(Json(mapper::to_response(result)))
}

/// Elimina un prodotto
#[utoipa::path(
    delete,
    path = "/api/v1/products/{id}",
    tag = "Products",
    operation_id = "deleteProduct",
    params(("id" = i64, Path)),
    responses(
        (status = 204, description = "Prodotto eliminato"),
        (status = 404, description = "Prodotto inesistente", body = ErrorResponse),
    )
)]
async fn delete(
    State(use_case): UseCase,
    PathParam(id): PathParam<i64>,
) -> Result<StatusCode, RestError> {
    validate_positive_id(id, "delete")?;
    let command = mapper::to_delete_command(id);
    blocking::run(move || use_case.delete(command)).await?;
    Ok(StatusCode::NO_CONTENT)
}

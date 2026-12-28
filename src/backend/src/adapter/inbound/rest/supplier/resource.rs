//! Rotte bloccanti `/api/v1/suppliers`. Un id inesistente o malformato produce 404.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::mapper;
use super::request::{
    CreateSupplierRequest, PatchSupplierRequest, ReplaceSupplierRequest, SearchSuppliersRequest,
};
use super::response::{SupplierPageResponse, SupplierResponse};
use crate::adapter::inbound::rest::blocking;
use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::{
    JsonBody, PathParam, QueryParams, validate, validate_body,
};
use crate::adapter::inbound::rest::response::{ErrorResponse, PagedResponse, created};
use crate::application::port::inbound::SupplierUseCase;

type UseCase = State<Arc<dyn SupplierUseCase>>;

pub fn router(use_case: Arc<dyn SupplierUseCase>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(search, create))
        .routes(routes!(get_by_id, replace, patch, delete))
        .with_state(use_case)
}

#[utoipa::path(
    get,
    path = "/api/v1/suppliers",
    operation_id = "searchSuppliers",
    tag = "Suppliers",
    summary = "Ricerca fornitori",
    description = "Lista paginata con filtri opzionali in querystring.",
    params(SearchSuppliersRequest),
    responses(
        (status = 200, description = "Pagina di fornitori", body = SupplierPageResponse),
        (status = 400, description = "Parametri non validi"),
    )
)]
async fn search(
    State(use_case): UseCase,
    QueryParams(request): QueryParams<SearchSuppliersRequest>,
) -> Result<Json<PagedResponse<SupplierResponse>>, RestError> {
    validate(&request, "search.request")?;
    let query = mapper::to_search_query(request)?;
    let page = blocking::run(move || use_case.search(query)).await?;
    Ok(Json(mapper::to_paged_response(page)))
}

#[utoipa::path(
    get,
    path = "/api/v1/suppliers/{id}",
    operation_id = "getSupplier",
    tag = "Suppliers",
    summary = "Dettaglio fornitore",
    params(("id" = String, Path, description = "Id del fornitore", example = "6763f0c2a1b2c3d4e5f60718")),
    responses(
        (status = 200, description = "Fornitore trovato", body = SupplierResponse),
        (status = 404, description = "Fornitore inesistente", body = ErrorResponse),
    )
)]
async fn get_by_id(
    State(use_case): UseCase,
    PathParam(id): PathParam<String>,
) -> Result<Json<SupplierResponse>, RestError> {
    let query = mapper::to_get_query(id);
    let result = blocking::run(move || use_case.get_by_id(query)).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/suppliers",
    operation_id = "createSupplier",
    tag = "Suppliers",
    summary = "Crea fornitore",
    request_body = CreateSupplierRequest,
    responses(
        (status = 201, description = "Fornitore creato; header Location valorizzato", body = SupplierResponse),
        (status = 400, description = "Request non valida"),
        (status = 409, description = "Codice fornitore gia' esistente", body = ErrorResponse),
    )
)]
async fn create(
    State(use_case): UseCase,
    uri: Uri,
    headers: HeaderMap,
    JsonBody(request): JsonBody<CreateSupplierRequest>,
) -> Result<Response, RestError> {
    let request = validate_body(request, "create")?;
    let command = mapper::to_create_command(request);
    let result = blocking::run(move || use_case.create(command)).await?;
    let id = result.id.clone();
    Ok(created(&uri, &headers, id, mapper::to_response(result)))
}

#[utoipa::path(
    put,
    path = "/api/v1/suppliers/{id}",
    operation_id = "replaceSupplier",
    tag = "Suppliers",
    summary = "Sostituisce interamente un fornitore",
    params(("id" = String, Path)),
    request_body = ReplaceSupplierRequest,
    responses(
        (status = 200, description = "Fornitore aggiornato", body = SupplierResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Fornitore inesistente", body = ErrorResponse),
        (status = 409, description = "Codice gia' usato da un altro fornitore", body = ErrorResponse),
    )
)]
async fn replace(
    State(use_case): UseCase,
    PathParam(id): PathParam<String>,
    JsonBody(request): JsonBody<ReplaceSupplierRequest>,
) -> Result<Json<SupplierResponse>, RestError> {
    let request = validate_body(request, "replace")?;
    let command = mapper::to_replace_command(id, request);
    let result = blocking::run(move || use_case.replace(command)).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/suppliers/{id}",
    operation_id = "patchSupplier",
    tag = "Suppliers",
    summary = "Aggiorna parzialmente un fornitore",
    description = "Solo i campi presenti e non null vengono modificati; categories sostituisce l'elenco.",
    params(("id" = String, Path)),
    request_body = PatchSupplierRequest,
    responses(
        (status = 200, description = "Fornitore aggiornato", body = SupplierResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Fornitore inesistente", body = ErrorResponse),
        (status = 409, description = "Codice gia' usato da un altro fornitore", body = ErrorResponse),
    )
)]
async fn patch(
    State(use_case): UseCase,
    PathParam(id): PathParam<String>,
    JsonBody(request): JsonBody<PatchSupplierRequest>,
) -> Result<Json<SupplierResponse>, RestError> {
    let request = validate_body(request, "patch")?;
    let command = mapper::to_patch_command(id, request);
    let result = blocking::run(move || use_case.patch(command)).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/suppliers/{id}",
    operation_id = "deleteSupplier",
    tag = "Suppliers",
    summary = "Elimina un fornitore",
    params(("id" = String, Path)),
    responses(
        (status = 204, description = "Fornitore eliminato"),
        (status = 404, description = "Fornitore inesistente", body = ErrorResponse),
    )
)]
async fn delete(
    State(use_case): UseCase,
    PathParam(id): PathParam<String>,
) -> Result<StatusCode, RestError> {
    let command = mapper::to_delete_command(id);
    blocking::run(move || use_case.delete(command)).await?;
    Ok(StatusCode::NO_CONTENT)
}

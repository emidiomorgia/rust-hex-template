//! Rotte di `/api/v1/reactive/suppliers`: stesso contratto HTTP della versione bloccante (request,
//! response, validazione, status ed errori), servito dal runtime asincrono. In piu' lo stream NDJSON.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use futures::{StreamExt, TryStreamExt};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapter::inbound::rest::blocking;
use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::{
    JsonBody, PathParam, QueryParams, validate, validate_body,
};
use crate::adapter::inbound::rest::ndjson::ndjson;
use crate::adapter::inbound::rest::response::{ErrorResponse, PagedResponse, created};
use crate::adapter::inbound::rest::supplier::mapper;
use crate::adapter::inbound::rest::supplier::request::{
    CreateSupplierRequest, PatchSupplierRequest, ReplaceSupplierRequest, SearchSuppliersRequest,
};
use crate::adapter::inbound::rest::supplier::response::{SupplierPageResponse, SupplierResponse};
use crate::application::port::inbound::reactive::ReactiveSupplierUseCase;

type UseCase = State<Arc<dyn ReactiveSupplierUseCase>>;

pub fn router(use_case: Arc<dyn ReactiveSupplierUseCase>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(search, create))
        .routes(routes!(stream))
        .routes(routes!(get_by_id, replace, patch, delete))
        .with_state(use_case)
}

#[utoipa::path(
    get,
    path = "/api/v1/reactive/suppliers",
    operation_id = "searchSuppliersReactive",
    tag = "Suppliers (reactive)",
    summary = "Ricerca fornitori (reattiva)",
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
    let page = use_case.search(query).await?;
    Ok(Json(mapper::to_paged_response(page)))
}

#[utoipa::path(
    get,
    path = "/api/v1/reactive/suppliers/stream",
    operation_id = "streamSuppliersReactive",
    tag = "Suppliers (reactive)",
    summary = "Flusso di fornitori (NDJSON)",
    description = "Un fornitore JSON per riga, letti dal cursore MongoDB, emessi man mano. Stessi filtri e ordinamento della ricerca; page e size sono ignorati.",
    params(SearchSuppliersRequest),
    responses(
        (status = 200, description = "Flusso di fornitori", body = SupplierResponse, content_type = "application/x-ndjson"),
    )
)]
async fn stream(
    State(use_case): UseCase,
    QueryParams(request): QueryParams<SearchSuppliersRequest>,
) -> Result<Response, RestError> {
    validate(&request, "stream.request")?;
    let query = mapper::to_search_query(request)?;
    ndjson(use_case.stream(query).map_ok(mapper::to_response).boxed()).await
}

#[utoipa::path(
    get,
    path = "/api/v1/reactive/suppliers/{id}",
    operation_id = "getSupplierReactive",
    tag = "Suppliers (reactive)",
    summary = "Dettaglio fornitore (reattivo)",
    params(("id" = String, Path, description = "Id del fornitore (ObjectId)", example = "665f1c2e8a1b2c3d4e5f6789")),
    responses(
        (status = 200, description = "Fornitore trovato", body = SupplierResponse),
        (status = 404, description = "Fornitore inesistente", body = ErrorResponse),
    )
)]
async fn get_by_id(
    State(use_case): UseCase,
    PathParam(id): PathParam<String>,
) -> Result<Json<SupplierResponse>, RestError> {
    let result = use_case.get_by_id(mapper::to_get_query(id)).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/reactive/suppliers",
    operation_id = "createSupplierReactive",
    tag = "Suppliers (reactive)",
    summary = "Crea fornitore (reattivo)",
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
    let result = blocking::detached(async move { use_case.create(command).await }).await?;
    let id = result.id.clone();
    Ok(created(&uri, &headers, id, mapper::to_response(result)))
}

#[utoipa::path(
    put,
    path = "/api/v1/reactive/suppliers/{id}",
    operation_id = "replaceSupplierReactive",
    tag = "Suppliers (reactive)",
    summary = "Sostituisce interamente un fornitore (reattivo)",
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
    let result = blocking::detached(async move { use_case.replace(command).await }).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/reactive/suppliers/{id}",
    operation_id = "patchSupplierReactive",
    tag = "Suppliers (reactive)",
    summary = "Aggiorna parzialmente un fornitore (reattivo)",
    description = "Solo i campi presenti e non null vengono modificati.",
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
    let result = blocking::detached(async move { use_case.patch(command).await }).await?;
    Ok(Json(mapper::to_response(result)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/reactive/suppliers/{id}",
    operation_id = "deleteSupplierReactive",
    tag = "Suppliers (reactive)",
    summary = "Elimina un fornitore (reattivo)",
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
    blocking::detached(async move { use_case.delete(command).await }).await?;
    Ok(StatusCode::NO_CONTENT)
}

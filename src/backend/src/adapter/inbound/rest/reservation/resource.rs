//! Rotte della sezione DDD + CQS: conoscono solo i due bus, non gli handler ne' il dominio.
//!
//! I command restituiscono al piu' un id; la rappresentazione nella risposta viene da una query successiva, che
//! legge lo stato confermato. Nessun thread del runtime si blocca: il lavoro bloccante lo sposta il bus.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use super::mapper;
use super::request::{
    AdjustStockRequest, ChangeReservationRequest, PatchReservationRequest, PlaceReservationRequest,
    RegisterStockItemRequest, SearchReservationsRequest, SearchStockItemsRequest,
};
use super::response::{
    ReservationPageResponse, ReservationResponse, StockItemPageResponse, StockItemResponse,
};
use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::{
    JsonBody, PathParam, QueryParams, validate, validate_body,
};
use crate::adapter::inbound::rest::response::{ErrorResponse, PagedResponse, created};
use crate::application::cqs::{CommandBus, QueryBus};
use crate::application::reservation::command::CancelReservationCommand;
use crate::application::reservation::query::{GetReservationQuery, GetStockItemQuery};

const TAG: &str = "Stock reservations (DDD + CQS)";

#[derive(Clone)]
struct Buses {
    commands: Arc<dyn CommandBus>,
    queries: Arc<dyn QueryBus>,
}

impl Buses {
    async fn reservation(&self, id: Uuid) -> Result<ReservationResponse, RestError> {
        let view = self.queries.dispatch(GetReservationQuery { id }).await?;
        Ok(mapper::to_reservation_response(view))
    }

    async fn stock_item(&self, sku: String) -> Result<StockItemResponse, RestError> {
        let view = self.queries.dispatch(GetStockItemQuery { sku }).await?;
        Ok(mapper::to_stock_item_response(view))
    }
}

pub fn router(commands: Arc<dyn CommandBus>, queries: Arc<dyn QueryBus>) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(routes!(search_reservations, place_reservation))
        .routes(routes!(
            get_reservation,
            change_reservation,
            patch_reservation,
            cancel_reservation
        ))
        .routes(routes!(search_stock_items, register_stock_item))
        .routes(routes!(adjust_stock))
        .with_state(Buses { commands, queries })
}

/// Ricerca prenotazioni
#[utoipa::path(
    get,
    path = "/api/v1/ddd/reservations",
    tag = TAG,
    operation_id = "searchReservations",
    params(SearchReservationsRequest),
    responses(
        (status = 200, description = "Pagina di prenotazioni", body = ReservationPageResponse),
        (status = 400, description = "Parametri non validi"),
    )
)]
async fn search_reservations(
    State(buses): State<Buses>,
    QueryParams(request): QueryParams<SearchReservationsRequest>,
) -> Result<Json<PagedResponse<ReservationResponse>>, RestError> {
    validate(&request, "searchReservations.request")?;
    let query = mapper::to_reservations_query(request)?;
    let page = buses.queries.dispatch(query).await?;
    Ok(Json(mapper::to_reservation_page(page)))
}

/// Dettaglio prenotazione
#[utoipa::path(
    get,
    path = "/api/v1/ddd/reservations/{id}",
    tag = TAG,
    operation_id = "getReservation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Prenotazione trovata", body = ReservationResponse),
        (status = 404, description = "Prenotazione inesistente", body = ErrorResponse),
    )
)]
async fn get_reservation(
    State(buses): State<Buses>,
    PathParam(id): PathParam<Uuid>,
) -> Result<Json<ReservationResponse>, RestError> {
    buses.reservation(id).await.map(Json)
}

/// Crea prenotazione
///
/// Salva la prenotazione, impegna la giacenza tramite domain event nella stessa transazione e, dopo il commit,
/// pubblica l'integration event su Kafka.
#[utoipa::path(
    post,
    path = "/api/v1/ddd/reservations",
    tag = TAG,
    operation_id = "placeReservation",
    request_body = PlaceReservationRequest,
    responses(
        (status = 201, description = "Prenotazione creata; header Location valorizzato", body = ReservationResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Nessuna giacenza per lo SKU", body = ErrorResponse),
        (status = 409, description = "Giacenza modificata da un'altra richiesta: riprovare", body = ErrorResponse),
        (status = 422, description = "Quota per cliente superata o merce insufficiente", body = ErrorResponse),
    )
)]
async fn place_reservation(
    State(buses): State<Buses>,
    uri: Uri,
    headers: HeaderMap,
    JsonBody(request): JsonBody<PlaceReservationRequest>,
) -> Result<Response, RestError> {
    let request = validate_body(request, "placeReservation")?;
    let command = mapper::to_place_command(request)?;
    let id = buses.commands.dispatch(command).await?;
    Ok(created(&uri, &headers, id, buses.reservation(id).await?))
}

/// Sostituisce quantita' e nota della prenotazione
#[utoipa::path(
    put,
    path = "/api/v1/ddd/reservations/{id}",
    tag = TAG,
    operation_id = "changeReservation",
    params(("id" = Uuid, Path)),
    request_body = ChangeReservationRequest,
    responses(
        (status = 200, description = "Prenotazione aggiornata", body = ReservationResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Prenotazione inesistente", body = ErrorResponse),
        (status = 409, description = "Modifica concorrente: riprovare", body = ErrorResponse),
        (status = 422, description = "Quota per cliente superata o merce insufficiente", body = ErrorResponse),
    )
)]
async fn change_reservation(
    State(buses): State<Buses>,
    PathParam(id): PathParam<Uuid>,
    JsonBody(request): JsonBody<ChangeReservationRequest>,
) -> Result<Json<ReservationResponse>, RestError> {
    let request = validate_body(request, "changeReservation")?;
    let command = mapper::to_change_command(id, request)?;
    buses.commands.dispatch(command).await?;
    buses.reservation(id).await.map(Json)
}

/// Aggiorna parzialmente una prenotazione
///
/// Solo i campi presenti e non null vengono modificati.
#[utoipa::path(
    patch,
    path = "/api/v1/ddd/reservations/{id}",
    tag = TAG,
    operation_id = "patchReservation",
    params(("id" = Uuid, Path)),
    request_body = PatchReservationRequest,
    responses(
        (status = 200, description = "Prenotazione aggiornata", body = ReservationResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "Prenotazione inesistente", body = ErrorResponse),
        (status = 409, description = "Modifica concorrente: riprovare", body = ErrorResponse),
        (status = 422, description = "Quota per cliente superata o merce insufficiente", body = ErrorResponse),
    )
)]
async fn patch_reservation(
    State(buses): State<Buses>,
    PathParam(id): PathParam<Uuid>,
    JsonBody(request): JsonBody<PatchReservationRequest>,
) -> Result<Json<ReservationResponse>, RestError> {
    let request = validate_body(request, "patchReservation")?;
    let command = mapper::to_patch_command(id, request);
    buses.commands.dispatch(command).await?;
    buses.reservation(id).await.map(Json)
}

/// Annulla una prenotazione
///
/// Elimina la prenotazione e libera la giacenza.
#[utoipa::path(
    delete,
    path = "/api/v1/ddd/reservations/{id}",
    tag = TAG,
    operation_id = "cancelReservation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Prenotazione annullata"),
        (status = 404, description = "Prenotazione inesistente", body = ErrorResponse),
        (status = 409, description = "Modifica concorrente: riprovare", body = ErrorResponse),
    )
)]
async fn cancel_reservation(
    State(buses): State<Buses>,
    PathParam(id): PathParam<Uuid>,
) -> Result<StatusCode, RestError> {
    let command = CancelReservationCommand { id };
    buses.commands.dispatch(command).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Elenco giacenze
///
/// Lista paginata in ordine di SKU.
#[utoipa::path(
    get,
    path = "/api/v1/ddd/stock-items",
    tag = TAG,
    operation_id = "searchStockItems",
    params(SearchStockItemsRequest),
    responses(
        (status = 200, description = "Pagina di giacenze", body = StockItemPageResponse),
        (status = 400, description = "Parametri non validi"),
    )
)]
async fn search_stock_items(
    State(buses): State<Buses>,
    QueryParams(request): QueryParams<SearchStockItemsRequest>,
) -> Result<Json<PagedResponse<StockItemResponse>>, RestError> {
    validate(&request, "searchStockItems.request")?;
    let query = mapper::to_stock_items_query(request)?;
    let page = buses.queries.dispatch(query).await?;
    Ok(Json(mapper::to_stock_item_page(page)))
}

/// Registra la giacenza di uno SKU
#[utoipa::path(
    post,
    path = "/api/v1/ddd/stock-items",
    tag = TAG,
    operation_id = "registerStockItem",
    request_body = RegisterStockItemRequest,
    responses(
        (status = 201, description = "Giacenza registrata", body = StockItemResponse),
        (status = 400, description = "Request non valida"),
        (status = 409, description = "SKU gia' registrato", body = ErrorResponse),
    )
)]
async fn register_stock_item(
    State(buses): State<Buses>,
    JsonBody(request): JsonBody<RegisterStockItemRequest>,
) -> Result<Response, RestError> {
    let request = validate_body(request, "registerStockItem")?;
    let command = mapper::to_register_command(request)?;
    let sku = command.sku.clone();
    buses.commands.dispatch(command).await?;
    let body = buses.stock_item(sku).await?;
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

/// Rettifica la giacenza fisica
#[utoipa::path(
    patch,
    path = "/api/v1/ddd/stock-items/{sku}",
    tag = TAG,
    operation_id = "adjustStock",
    params(("sku" = String, Path)),
    request_body = AdjustStockRequest,
    responses(
        (status = 200, description = "Giacenza aggiornata", body = StockItemResponse),
        (status = 400, description = "Request non valida"),
        (status = 404, description = "SKU inesistente", body = ErrorResponse),
        (status = 409, description = "Modifica concorrente: riprovare", body = ErrorResponse),
        (status = 422, description = "Valore inferiore alla quantita' gia' impegnata", body = ErrorResponse),
    )
)]
async fn adjust_stock(
    State(buses): State<Buses>,
    PathParam(sku): PathParam<String>,
    JsonBody(request): JsonBody<AdjustStockRequest>,
) -> Result<Json<StockItemResponse>, RestError> {
    let request = validate_body(request, "adjustStock")?;
    let command = mapper::to_adjust_command(sku.clone(), request)?;
    buses.commands.dispatch(command).await?;
    buses.stock_item(sku).await.map(Json)
}

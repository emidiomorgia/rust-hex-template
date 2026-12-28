use std::sync::Arc;

use bigdecimal::BigDecimal;
use utoipa_axum::router::OpenApiRouter;

use crate::adapter::inbound::rest::reservation::resource;
use crate::adapter::outbound::bus::memory::{InMemoryCommandBus, InMemoryQueryBus};
use crate::adapter::outbound::persistence::postgres::diesel::PgPool;
use crate::adapter::outbound::persistence::postgres::diesel::reservation::{
    DieselReservationReadRepository, DieselReservationUnitOfWorkFactory,
};
use crate::application::clock::Clock;
use crate::application::reservation::command::{
    AdjustStockCommand, CancelReservationCommand, ChangeReservationCommand,
    PatchReservationCommand, PlaceReservationCommand, RegisterStockItemCommand,
};
use crate::application::reservation::handler::{
    ReservationCommandHandler, ReservationDomainEventHandler, ReservationQueryHandler,
};
use crate::application::reservation::port::ReservationIntegrationEventPublisher;
use crate::application::reservation::query::{
    GetReservationQuery, GetStockItemQuery, SearchReservationsQuery, SearchStockItemsQuery,
};
use crate::domain::exception::BoxError;
use crate::domain::reservation::event::{
    ReservationCancelled, ReservationPlaced, ReservationQuantityChanged,
};

/// Sezione DDD + CQS: `/api/v1/ddd`. Registra ogni handler sul bus; uno doppio ferma l'avvio.
pub fn routes(
    pool: PgPool,
    publisher: Arc<dyn ReservationIntegrationEventPublisher>,
    clock: Arc<dyn Clock>,
    max_customer_share: BigDecimal,
) -> Result<OpenApiRouter, BoxError> {
    let commands = Arc::new(ReservationCommandHandler::new(max_customer_share, clock));
    let events = Arc::new(ReservationDomainEventHandler::new(publisher));
    let units_of_work = Arc::new(DieselReservationUnitOfWorkFactory(pool.clone()));
    let command_bus = InMemoryCommandBus::builder(units_of_work)
        .command::<PlaceReservationCommand>(commands.clone())?
        .command::<ChangeReservationCommand>(commands.clone())?
        .command::<PatchReservationCommand>(commands.clone())?
        .command::<CancelReservationCommand>(commands.clone())?
        .command::<RegisterStockItemCommand>(commands.clone())?
        .command::<AdjustStockCommand>(commands)?
        .event::<ReservationPlaced>(events.clone())
        .event::<ReservationQuantityChanged>(events.clone())
        .event::<ReservationCancelled>(events)
        .build();

    let repository = Arc::new(DieselReservationReadRepository::new(pool));
    let queries = Arc::new(ReservationQueryHandler::new(repository));
    let query_bus = InMemoryQueryBus::default()
        .query::<GetReservationQuery>(queries.clone())?
        .query::<SearchReservationsQuery>(queries.clone())?
        .query::<GetStockItemQuery>(queries.clone())?
        .query::<SearchStockItemsQuery>(queries)?;
    Ok(resource::router(Arc::new(command_bus), Arc::new(query_bus)))
}

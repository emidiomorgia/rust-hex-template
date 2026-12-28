use std::sync::Arc;

use crate::application::cqs::QueryHandler;
use crate::application::pagination::PageResult;
use crate::application::reservation::port::ReservationReadRepository;
use crate::application::reservation::query::{
    GetReservationQuery, GetStockItemQuery, SearchReservationsQuery, SearchStockItemsQuery,
};
use crate::application::reservation::view::{ReservationView, StockItemView};
use crate::domain::exception::DomainError;

/// Application service, lato query: legge le view, non carica aggregati e non scrive.
pub struct ReservationQueryHandler {
    read_repository: Arc<dyn ReservationReadRepository>,
}

impl ReservationQueryHandler {
    pub fn new(read_repository: Arc<dyn ReservationReadRepository>) -> Self {
        Self { read_repository }
    }
}

impl QueryHandler<GetReservationQuery> for ReservationQueryHandler {
    fn handle(&self, query: GetReservationQuery) -> Result<ReservationView, DomainError> {
        self.read_repository
            .find_reservation(query.id)?
            .ok_or(DomainError::ReservationNotFound(query.id))
    }
}

impl QueryHandler<SearchReservationsQuery> for ReservationQueryHandler {
    fn handle(
        &self,
        query: SearchReservationsQuery,
    ) -> Result<PageResult<ReservationView>, DomainError> {
        self.read_repository.search_reservations(
            query.sku.as_deref(),
            query.customer_code.as_deref(),
            &query.page,
        )
    }
}

impl QueryHandler<GetStockItemQuery> for ReservationQueryHandler {
    fn handle(&self, query: GetStockItemQuery) -> Result<StockItemView, DomainError> {
        self.read_repository
            .find_stock_item(&query.sku)?
            .ok_or(DomainError::StockItemNotFound(query.sku))
    }
}

impl QueryHandler<SearchStockItemsQuery> for ReservationQueryHandler {
    fn handle(
        &self,
        query: SearchStockItemsQuery,
    ) -> Result<PageResult<StockItemView>, DomainError> {
        self.read_repository
            .search_stock_items(query.sku.as_deref(), &query.page)
    }
}

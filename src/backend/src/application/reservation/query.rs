use uuid::Uuid;

use crate::application::cqs::Query;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::reservation::view::{ReservationView, StockItemView};

/// Dettaglio di una prenotazione.
#[derive(Debug, Clone, PartialEq)]
pub struct GetReservationQuery {
    pub id: Uuid,
}

impl Query for GetReservationQuery {
    type Response = ReservationView;
}

/// Ricerca paginata delle prenotazioni.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchReservationsQuery {
    pub sku: Option<String>,
    pub customer_code: Option<String>,
    pub page: PageRequest,
}

impl Query for SearchReservationsQuery {
    type Response = PageResult<ReservationView>;
}

/// Dettaglio di una giacenza.
#[derive(Debug, Clone, PartialEq)]
pub struct GetStockItemQuery {
    pub sku: String,
}

impl Query for GetStockItemQuery {
    type Response = StockItemView;
}

/// Ricerca paginata delle giacenze.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchStockItemsQuery {
    pub sku: Option<String>,
    pub page: PageRequest,
}

impl Query for SearchStockItemsQuery {
    type Response = PageResult<StockItemView>;
}

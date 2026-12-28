//! Prenotazioni e giacenze: due aggregati, un domain service, domain event.

pub mod event;
mod policy;
mod repository;
mod stock_item;
mod stock_reservation;

pub use policy::ReservationPolicy;
pub use repository::{StockItemRepository, StockReservationRepository};
pub use stock_item::StockItem;
pub use stock_reservation::StockReservation;

use crate::domain::exception::DomainError;

fn require_positive(quantity: i32) -> Result<(), DomainError> {
    if quantity > 0 {
        Ok(())
    } else {
        Err(DomainError::InvalidArgument("quantity must be > 0".into()))
    }
}

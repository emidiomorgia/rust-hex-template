//! Prenotazioni e giacenze: unit of work con lock ottimistico per i command, proiezioni per le query.

mod read;
mod unit_of_work;

pub use read::DieselReservationReadRepository;
pub use unit_of_work::{DieselReservationUnitOfWork, DieselReservationUnitOfWorkFactory};

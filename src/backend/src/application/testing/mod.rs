//! Fake condivisi dai test dei service, bloccanti e reattivi.

mod clock;
pub mod insights;
pub mod product;
pub mod reactive_product;
pub mod reactive_supplier;
pub mod reservation;
pub mod supplier;

pub use clock::MutableClock;

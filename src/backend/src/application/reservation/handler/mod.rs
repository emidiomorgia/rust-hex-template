//! Application service della sezione: un `impl` per messaggio, invocato dal bus.

mod command;
mod domain_event;
mod query;

pub use command::ReservationCommandHandler;
pub use domain_event::ReservationDomainEventHandler;
pub use query::ReservationQueryHandler;

#[cfg(test)]
mod tests;

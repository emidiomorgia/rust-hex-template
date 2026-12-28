//! Kafka in uscita: un producer condiviso, un `Emitter` per topic e un publisher per ogni port.

pub mod emitter;
pub mod message;
pub mod producer;
pub mod product;
pub mod reactive_product;
pub mod reservation;

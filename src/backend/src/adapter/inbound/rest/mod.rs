//! Adapter di ingresso REST: validazione del contratto HTTP, mappatura request -> command/query,
//! chiamata della port di ingresso, mappatura result -> response.

pub mod blocking;
pub mod error;
pub mod extract;
pub mod insights;
pub mod ndjson;
pub mod product;
pub mod reactive;
pub mod reservation;
pub mod response;
pub mod supplier;

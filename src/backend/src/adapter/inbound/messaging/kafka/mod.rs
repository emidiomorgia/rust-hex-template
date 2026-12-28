//! Kafka in ingresso: validazione del messaggio, mappatura in command e chiamata della port di ingresso.
//!
//! `channel` e `dead_letter` fanno cio' che in Java faceva SmallRye: consumo, conferma degli offset, DLQ.

pub mod channel;
pub mod dead_letter;
pub mod error;
pub mod mapper;
pub mod message;
pub mod product_imported;
pub mod reactive;

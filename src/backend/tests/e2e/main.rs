//! Test end-to-end: applicazione completa su HTTP reale, con PostgreSQL, MongoDB e Kafka in container.

mod category_insights_resource;
#[path = "../common/mod.rs"]
mod common;
mod health_and_open_api;
#[path = "../common/kafka.rs"]
mod kafka;
mod product_kafka;
mod product_resource;
mod reactive_product_kafka;
mod reactive_product_resource;
mod reactive_supplier_resource;
mod request_body;
mod reservation_kafka;
mod reservation_resource;
mod supplier_resource;
mod support;

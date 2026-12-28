//! Test di integrazione degli adapter su PostgreSQL e MongoDB reali (tag JUnit `database` nell'originale).

mod category_statistics_persistence_adapter;
mod command_bus;
#[path = "../common/mod.rs"]
mod common;
mod product_persistence_adapter;
mod reactive_product_persistence_adapter;
mod reactive_supplier_persistence_adapter;
mod reservation_unit_of_work;
mod supplier_persistence_adapter;
mod support;

//! PostgreSQL: `diesel` per lo stack bloccante, `sqlx` per quello reattivo, sulle stesse tabelle.

pub mod diesel;
pub mod sqlx;
mod statistics;

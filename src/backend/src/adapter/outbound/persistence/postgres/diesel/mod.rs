//! Stack bloccante: Diesel, driver sincrono con pool r2d2.

pub mod product;
pub mod reservation;
pub mod schema;
pub mod statistics;
mod transaction;

use diesel::PgConnection;
use diesel::r2d2::{ConnectionManager, Pool, PooledConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::domain::exception::{BoxError, DomainError};

pub use transaction::{ConnectionSource, DieselTransaction};

pub type PgPool = Pool<ConnectionManager<PgConnection>>;
pub type PgPooledConnection = PooledConnection<ConnectionManager<PgConnection>>;

const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

/// Applica le migrazioni mancanti, equivalente di `quarkus.flyway.migrate-at-start`.
pub fn run_migrations(pool: &PgPool) -> Result<(), BoxError> {
    pool.get()?.run_pending_migrations(MIGRATIONS)?;
    Ok(())
}

pub(crate) fn db_error(error: diesel::result::Error) -> DomainError {
    DomainError::infrastructure(error)
}

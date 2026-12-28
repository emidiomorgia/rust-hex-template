//! MongoDB: documento, filtri e indici condivisi, piu' un adapter per ciascun driver (sync e async).

pub mod document;
pub mod indexes;
pub mod queries;
pub mod reactive_supplier;
pub mod supplier;

use async_trait::async_trait;
use mongodb::Database;
use mongodb::bson::doc;

use crate::adapter::inbound::health::ReadinessCheck;

pub const DATABASE: &str = "catalog";

/// Readiness di MongoDB.
pub struct MongoReadiness(pub Database);

#[async_trait]
impl ReadinessCheck for MongoReadiness {
    fn name(&self) -> &'static str {
        "MongoDB connection health check"
    }

    async fn check(&self) -> Result<(), String> {
        self.0
            .run_command(doc! {"ping": 1})
            .await
            .map(drop)
            .map_err(|e| e.to_string())
    }
}

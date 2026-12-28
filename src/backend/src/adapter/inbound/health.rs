//! Health check: `/health`, `/health/live`, `/health/ready`, `/health/started`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use futures::future::join_all;
use serde::Serialize;
use serde_json::{Value, json};

const CHECK_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Status {
    Up,
    Down,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub name: &'static str,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub status: Status,
    pub checks: Vec<Check>,
}

/// Dipendenza da verificare in readiness; l'implementazione sta nell'adapter della tecnologia.
#[async_trait]
pub trait ReadinessCheck: Send + Sync {
    fn name(&self) -> &'static str;
    async fn check(&self) -> Result<(), String>;
}

type Checks = Arc<[Arc<dyn ReadinessCheck>]>;

pub fn router(readiness: Vec<Arc<dyn ReadinessCheck>>) -> Router {
    Router::new()
        .route("/health", get(all))
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route("/health/started", get(started))
        .with_state(readiness.into())
}

/// Il processo e' vivo e risponde.
fn liveness_check() -> Check {
    Check {
        name: "catalog-service",
        status: Status::Up,
        data: Some(json!({"architecture": "hexagonal"})),
    }
}

/// Utile come startup probe: il server ascolta solo ad avvio completato.
fn startup_check() -> Check {
    Check {
        name: "catalog-service-started",
        status: Status::Up,
        data: None,
    }
}

async fn readiness_checks(checks: &Checks) -> Vec<Check> {
    join_all(checks.iter().map(|check| async move {
        let failure = match tokio::time::timeout(CHECK_TIMEOUT, check.check()).await {
            Ok(Ok(())) => None,
            Ok(Err(reason)) => Some(reason),
            Err(_) => Some("timeout".to_owned()),
        };
        if let Some(reason) = &failure {
            tracing::warn!(check = check.name(), reason, "Readiness check fallito");
        }
        Check {
            name: check.name(),
            status: if failure.is_none() {
                Status::Up
            } else {
                Status::Down
            },
            data: None,
        }
    }))
    .await
}

async fn all(State(checks): State<Checks>) -> (StatusCode, Json<Report>) {
    let mut results = vec![liveness_check(), startup_check()];
    results.extend(readiness_checks(&checks).await);
    report(results)
}

async fn live() -> (StatusCode, Json<Report>) {
    report(vec![liveness_check()])
}

async fn ready(State(checks): State<Checks>) -> (StatusCode, Json<Report>) {
    report(readiness_checks(&checks).await)
}

async fn started() -> (StatusCode, Json<Report>) {
    report(vec![startup_check()])
}

fn report(checks: Vec<Check>) -> (StatusCode, Json<Report>) {
    if checks.iter().all(|c| c.status == Status::Up) {
        let status = Status::Up;
        (StatusCode::OK, Json(Report { status, checks }))
    } else {
        let status = Status::Down;
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(Report { status, checks }),
        )
    }
}

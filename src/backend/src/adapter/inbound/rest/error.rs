//! Traduzione degli errori applicativi in risposte HTTP, equivalente di `RestExceptionMappers`.

use axum::Json;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::Utc;

use crate::adapter::inbound::rest::response::{ErrorResponse, FieldViolation, ViolationReport};
use crate::adapter::validation::Violation;
use crate::application::exception::ApplicationError;
use crate::domain::exception::{BoxError, DomainError};

#[derive(Debug)]
pub enum RestError {
    Application(ApplicationError),
    /// Vincoli della request violati: 400 con l'elenco dei campi.
    Violations(Vec<Violation>),
    /// Corpo assente, malformato o di tipo sbagliato: 400.
    MalformedBody(String),
    /// Parametro di path o querystring non convertibile: 404, come in JAX-RS.
    UnconvertibleParameter,
    /// Errore imprevisto: 500, dettagli solo nel log.
    Internal(BoxError),
}

impl RestError {
    pub fn internal(error: impl Into<BoxError>) -> Self {
        Self::Internal(error.into())
    }
}

impl From<ApplicationError> for RestError {
    fn from(error: ApplicationError) -> Self {
        Self::Application(error)
    }
}

impl From<DomainError> for RestError {
    fn from(error: DomainError) -> Self {
        Self::Application(error.into())
    }
}

/// Dati dell'errore in attesa del path, che solo il middleware conosce.
#[derive(Debug, Clone)]
struct PendingError {
    code: &'static str,
    message: String,
}

impl IntoResponse for RestError {
    fn into_response(self) -> Response {
        match self {
            Self::Application(error) => application_response(error),
            Self::Violations(violations) => violation_response(violations),
            Self::MalformedBody(message) => {
                pending(StatusCode::BAD_REQUEST, "INVALID_ARGUMENT", message)
            }
            Self::UnconvertibleParameter => StatusCode::NOT_FOUND.into_response(),
            Self::Internal(error) => internal_response(&error),
        }
    }
}

fn application_response(error: ApplicationError) -> Response {
    let (status, code) = match &error {
        ApplicationError::InsightsTimeout { .. } => {
            (StatusCode::SERVICE_UNAVAILABLE, "INSIGHTS_TIMEOUT")
        }
        ApplicationError::Domain(domain) => {
            let status = match domain {
                DomainError::ProductNotFound(_)
                | DomainError::SupplierNotFound(_)
                | DomainError::ReservationNotFound(_)
                | DomainError::StockItemNotFound(_) => StatusCode::NOT_FOUND,
                DomainError::DuplicateSku(_)
                | DomainError::DuplicateSupplierCode(_)
                | DomainError::DuplicateStockItem(_)
                | DomainError::ConcurrentUpdate { .. } => StatusCode::CONFLICT,
                DomainError::CustomerShareExceeded { .. }
                | DomainError::InsufficientStock { .. }
                | DomainError::StockBelowAllocated { .. } => StatusCode::UNPROCESSABLE_ENTITY,
                DomainError::InvalidArgument(_) => StatusCode::BAD_REQUEST,
                DomainError::IllegalState(_) | DomainError::Infrastructure(_) => {
                    return internal_response(&error);
                }
            };
            (status, domain.code())
        }
    };
    pending(status, code, error.to_string())
}

fn violation_response(violations: Vec<Violation>) -> Response {
    let status = StatusCode::BAD_REQUEST;
    let report = ViolationReport {
        title: "Constraint Violation",
        status: status.as_u16(),
        violations: violations
            .into_iter()
            .map(|v| FieldViolation {
                field: v.field,
                message: v.message,
            })
            .collect(),
    };
    (status, Json(report)).into_response()
}

fn internal_response(error: &dyn std::fmt::Debug) -> Response {
    tracing::error!(?error, "Errore imprevisto nella gestione della richiesta");
    pending(
        StatusCode::INTERNAL_SERVER_ERROR,
        "INTERNAL_ERROR",
        "Internal server error".into(),
    )
}

fn pending(status: StatusCode, code: &'static str, message: String) -> Response {
    let mut response = status.into_response();
    response
        .extensions_mut()
        .insert(PendingError { code, message });
    response
}

/// Middleware: completa il corpo degli errori con il path della richiesta.
pub async fn render_errors(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let mut response = next.run(request).await;
    let Some(PendingError { code, message }) = response.extensions_mut().remove() else {
        return response;
    };
    let status = response.status();
    let body = ErrorResponse {
        status: status.as_u16(),
        code: code.to_owned(),
        message,
        path,
        timestamp: Utc::now(),
    };
    (status, Json(body)).into_response()
}

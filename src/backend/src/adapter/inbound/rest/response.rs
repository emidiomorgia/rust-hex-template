use axum::Json;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::pagination::PageResult;

/// 201 con `Location` assoluto: URL della richiesta seguito dall'id, come `UriInfo.getAbsolutePathBuilder()`.
pub fn created(
    uri: &Uri,
    headers: &HeaderMap,
    id: impl ToString,
    body: impl Serialize,
) -> Response {
    let path = format!("{}/{}", uri.path().trim_end_matches('/'), id.to_string());
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .or_else(|| uri.authority().map(|authority| authority.as_str()));
    let location = match host {
        Some(host) => format!("{}://{host}{path}", uri.scheme_str().unwrap_or("http")),
        None => path,
    };
    let headers = [(header::LOCATION, location)];
    (StatusCode::CREATED, headers, Json(body)).into_response()
}

/// Errore applicativo
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorResponse {
    #[schema(example = 404)]
    pub status: u16,
    #[schema(example = "PRODUCT_NOT_FOUND")]
    pub code: String,
    #[schema(example = "Product 42 not found")]
    pub message: String,
    #[schema(example = "/api/v1/products/42")]
    pub path: String,
    pub timestamp: DateTime<Utc>,
}

/// Pagina di risultati
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PagedResponse<T> {
    pub items: Vec<T>,
    #[schema(example = 0)]
    pub page: i32,
    #[schema(example = 20)]
    pub size: i32,
    #[schema(example = 57)]
    pub total_elements: i64,
    #[schema(example = 3)]
    pub total_pages: i32,
}

impl<T> PagedResponse<T> {
    pub fn from_page<R>(page: PageResult<R>, mapper: impl FnMut(R) -> T) -> Self {
        Self {
            page: page.page,
            size: page.size,
            total_elements: page.total_elements,
            total_pages: page.total_pages(),
            items: page.content.into_iter().map(mapper).collect(),
        }
    }
}

/// Violazioni dei vincoli della request
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ViolationReport {
    #[schema(example = "Constraint Violation")]
    pub title: &'static str,
    #[schema(example = 400)]
    pub status: u16,
    pub violations: Vec<FieldViolation>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldViolation {
    #[schema(example = "create.request.sku")]
    pub field: String,
    #[schema(example = "must not be blank")]
    pub message: String,
}

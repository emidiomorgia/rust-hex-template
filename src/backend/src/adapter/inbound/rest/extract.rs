//! Estrattori con le regole di conversione di JAX-RS.

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::request::Parts;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};

use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::validation::{Validate, Validator, Violation};

/// Parametro di path; un valore non convertibile (id non numerico, UUID malformato) da' 404.
#[derive(Debug)]
pub struct PathParam<T>(pub T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for PathParam<T> {
    type Rejection = RestError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, RestError> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(value)| Self(value))
            .map_err(|_| RestError::UnconvertibleParameter)
    }
}

/// Parametri in querystring; un valore non convertibile da' 404.
#[derive(Debug)]
pub struct QueryParams<T>(pub T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for QueryParams<T> {
    type Rejection = RestError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, RestError> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(value)| Self(value))
            .map_err(|_| RestError::UnconvertibleParameter)
    }
}

/// Corpo JSON; malformato da' 400. Assente o `null` vale `None`: lo rifiuta `validate_body`, come `@NotNull`.
#[derive(Debug)]
pub struct JsonBody<T>(pub Option<T>);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for JsonBody<T> {
    type Rejection = RestError;

    async fn from_request(request: Request, state: &S) -> Result<Self, RestError> {
        let (parts, body) = request.into_parts();
        let bytes = Bytes::from_request(Request::from_parts(parts.clone(), body), state)
            .await
            .map_err(|rejection| RestError::MalformedBody(rejection.body_text()))?;
        if bytes.is_empty() {
            return Ok(Self(None));
        }
        Json::<Option<T>>::from_request(Request::from_parts(parts, Body::from(bytes)), state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|rejection| RestError::MalformedBody(rejection.body_text()))
    }
}

/// Verifica i vincoli della request. `path` e' il prefisso dei campi, es. `create.request`.
pub fn validate(request: &impl Validate, path: &str) -> Result<(), RestError> {
    reject_if_any(request.violations(path))
}

/// `@Valid @NotNull` sul corpo: lo restituisce se presente e valido.
pub fn validate_body<T: Validate>(body: Option<T>, method: &str) -> Result<T, RestError> {
    check_body(body, method, Vec::new())
}

/// Come `validate_body`, con `@Positive` sull'id di path: la risposta elenca tutte le violazioni insieme.
pub fn validate_id_and_body<T: Validate>(
    id: i64,
    body: Option<T>,
    method: &str,
) -> Result<T, RestError> {
    let mut validator = Validator::new(method);
    validator.positive("id", Some(id));
    check_body(body, method, validator.into_violations())
}

fn check_body<T: Validate>(
    body: Option<T>,
    method: &str,
    mut violations: Vec<Violation>,
) -> Result<T, RestError> {
    let Some(body) = body else {
        let mut validator = Validator::new(method);
        validator.not_null("request", &body);
        violations.extend(validator.into_violations());
        return Err(RestError::Violations(violations));
    };
    violations.extend(body.violations(&format!("{method}.request")));
    reject_if_any(violations)?;
    Ok(body)
}

/// Booleano in querystring come `Boolean.valueOf`: `true` in qualunque grafia, ogni altro testo e' `false`.
pub fn java_boolean<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<bool>, D::Error> {
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.map(|v| v.eq_ignore_ascii_case("true")))
}

/// `@Positive` su un id di path; `method` e' il nome dell'operazione, es. `getById`.
pub fn validate_positive_id(id: i64, method: &str) -> Result<(), RestError> {
    let mut validator = Validator::new(method);
    validator.positive("id", Some(id));
    reject_if_any(validator.into_violations())
}

fn reject_if_any(violations: Vec<Violation>) -> Result<(), RestError> {
    if violations.is_empty() {
        Ok(())
    } else {
        Err(RestError::Violations(violations))
    }
}

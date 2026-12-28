//! Risposta `application/x-ndjson`: un oggetto JSON per riga, emesso man mano.

use axum::body::{Body, Bytes};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use futures::stream::BoxStream;
use futures::{StreamExt, TryStreamExt};
use serde::Serialize;

use crate::adapter::inbound::rest::error::RestError;
use crate::domain::exception::{BoxError, DomainError};

pub const NDJSON: &str = "application/x-ndjson";

/// Il client regola il ritmo: lo stream avanza solo quando c'e' spazio per scrivere.
///
/// Un errore prima del primo elemento diventa una normale risposta di errore. Dopo, lo status 200 e' gia'
/// partito: la connessione si interrompe e l'errore va nel log.
pub async fn ndjson<T: Serialize + Send + 'static>(
    items: BoxStream<'static, Result<T, DomainError>>,
) -> Result<Response, RestError> {
    let mut items = items.peekable();
    if let Some(Err(error)) = std::pin::Pin::new(&mut items).next_if(Result::is_err).await {
        return Err(error.into());
    }
    let lines = items.map(|item| to_line(&item?)).inspect_err(|error| {
        tracing::error!(%error, "Stream NDJSON interrotto");
    });
    let content_type = [(header::CONTENT_TYPE, NDJSON)];
    Ok((content_type, Body::from_stream(lines)).into_response())
}

fn to_line(item: &impl Serialize) -> Result<Bytes, BoxError> {
    let mut line = serde_json::to_vec(item)?;
    line.push(b'\n');
    Ok(line.into())
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use futures::stream;

    use super::*;

    fn failure() -> DomainError {
        DomainError::IllegalState("boom".into())
    }

    #[tokio::test]
    async fn writes_one_object_per_line() {
        let response = ndjson(stream::iter([Ok(1), Ok(2)]).boxed()).await.unwrap();
        assert_eq!(response.headers()[header::CONTENT_TYPE], NDJSON);
        let body = to_bytes(response.into_body(), 100).await.unwrap();
        assert_eq!(body, "1\n2\n");
    }

    #[tokio::test]
    async fn an_error_before_the_first_item_is_a_regular_error() {
        assert!(
            ndjson(stream::iter([Err::<i32, _>(failure())]).boxed())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_later_error_interrupts_the_body() {
        let items = stream::iter([Ok(1), Err(failure())]).boxed();
        let response = ndjson(items).await.unwrap();
        assert!(to_bytes(response.into_body(), 100).await.is_err());
    }
}

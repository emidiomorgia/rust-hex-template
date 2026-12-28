use tokio::task;

use crate::adapter::inbound::rest::error::RestError;

/// Esegue un caso d'uso bloccante su un thread dedicato al lavoro bloccante, come un worker thread di
/// Quarkus: il thread del runtime resta libero di servire altre richieste.
///
/// Il lavoro arriva in fondo anche se il client si disconnette.
pub async fn run<T, E>(work: impl FnOnce() -> Result<T, E> + Send + 'static) -> Result<T, RestError>
where
    T: Send + 'static,
    E: Into<RestError> + Send + 'static,
{
    task::spawn_blocking(work)
        .await
        .map_err(RestError::internal)?
        .map_err(Into::into)
}

/// Esegue una scrittura reattiva in un task proprio. Se il client si disconnette axum cancella la future
/// dell'handler: senza un task separato l'evento potrebbe perdersi tra il commit e la pubblicazione.
pub async fn detached<T, E>(
    work: impl Future<Output = Result<T, E>> + Send + 'static,
) -> Result<T, RestError>
where
    T: Send + 'static,
    E: Into<RestError> + Send + 'static,
{
    task::spawn(work)
        .await
        .map_err(RestError::internal)?
        .map_err(Into::into)
}

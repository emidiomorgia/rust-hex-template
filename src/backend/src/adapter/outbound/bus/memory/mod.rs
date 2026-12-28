//! Command e query bus in memoria. Ogni messaggio e' consegnato su un thread bloccante diverso da quello del
//! chiamante, come faceva `fireAsync` con `@ObservesAsync`.

mod command_bus;
mod query_bus;

use tokio::task;

use crate::domain::exception::{BoxError, DomainError};

pub use command_bus::InMemoryCommandBus;
pub use query_bus::InMemoryQueryBus;

/// Esegue una consegna su un thread bloccante e ne registra l'esito nel log.
///
/// Un panic dell'handler diventa un errore: la transazione viene annullata come per ogni altro fallimento.
async fn deliver<T: Send + 'static>(
    name: &'static str,
    work: impl FnOnce() -> Result<T, DomainError> + Send + 'static,
) -> Result<T, DomainError> {
    let result = task::spawn_blocking(work)
        .await
        .unwrap_or_else(|panic| Err(DomainError::infrastructure(panic)));
    match &result {
        Ok(_) => {}
        Err(error @ (DomainError::IllegalState(_) | DomainError::Infrastructure(_))) => {
            tracing::error!(%error, "Errore nella gestione di {name}");
        }
        // Le regole di dominio violate sono esiti previsti
        Err(error) => tracing::debug!(code = error.code(), %error, "{name} rifiutato"),
    }
    result
}

fn no_handler(name: &str) -> DomainError {
    DomainError::IllegalState(format!("No handler for {name}"))
}

fn duplicate_handler(name: &str) -> BoxError {
    format!("{name} has more than one handler").into()
}

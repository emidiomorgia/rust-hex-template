use std::time::Duration;

use thiserror::Error;

use crate::domain::exception::DomainError;

/// Errori del livello applicativo: quelli di dominio piu' quelli che il dominio non conosce.
#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("Insight della categoria '{category}' non calcolati entro {} ms", timeout.as_millis())]
    InsightsTimeout { category: String, timeout: Duration },
}

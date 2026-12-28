//! Calcolo CPU bound della domanda simulata.

mod monte_carlo;
mod splittable_random;

use bigdecimal::BigDecimal;

use crate::domain::exception::DomainError;

pub use monte_carlo::MonteCarloDemandSimulator;

/// Esito della simulazione della domanda giornaliera di una categoria.
#[derive(Debug, Clone, PartialEq)]
pub struct DemandSimulation {
    pub iterations: i32,
    pub expected_daily_demand: BigDecimal,
    pub standard_deviation: BigDecimal,
    pub stockout_probability: BigDecimal,
}

/// Trait per poter sostituire il calcolo nei test del service (lento, in errore, sincronizzato).
pub trait DemandSimulator: Send + Sync {
    fn simulate(&self, category: &str, iterations: i32) -> Result<DemandSimulation, DomainError>;
}

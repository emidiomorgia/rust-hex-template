use std::f64::consts::PI;
use std::str::FromStr;

use bigdecimal::{BigDecimal, RoundingMode};

use super::splittable_random::{SplittableRandom, java_hash_code};
use super::{DemandSimulation, DemandSimulator};
use crate::domain::exception::DomainError;

const SIGMA: f64 = 0.25;
/// Correzione della media lognormale: E[exp(SIGMA*Z - SIGMA^2/2)] = 1.
const MEAN_CORRECTION: f64 = SIGMA * SIGMA / 2.0;
const WEEKLY_AMPLITUDE: f64 = 0.15;
const STOCKOUT_FACTOR: f64 = 1.5;

/// Simulazione Monte Carlo della domanda giornaliera: l'operazione CPU bound dello use case.
///
/// Solo aritmetica in memoria: il tempo cresce linearmente con le iterazioni. Per ognuna:
/// 1. variabile normale standard con Box-Muller;
/// 2. domanda lognormale attorno a una base che dipende dalla categoria;
/// 3. fattore stagionale settimanale.
///
/// Media e deviazione standard con l'algoritmo di Welford (memoria costante). Il seed deriva dalla
/// categoria, quindi a parita' di input il risultato e' sempre lo stesso.
pub struct MonteCarloDemandSimulator;

impl DemandSimulator for MonteCarloDemandSimulator {
    fn simulate(&self, category: &str, iterations: i32) -> Result<DemandSimulation, DomainError> {
        if iterations <= 0 {
            return Err(DomainError::InvalidArgument(
                "iterations deve essere positivo".into(),
            ));
        }
        let seed = i64::from(java_hash_code(&category.to_lowercase()));
        let mut random = SplittableRandom::new(seed);
        let base = (50 + seed.rem_euclid(50)) as f64;
        let stockout_threshold = base * STOCKOUT_FACTOR;

        let mut mean = 0.0;
        let mut m2 = 0.0;
        let mut stockouts = 0_i64;
        for i in 1..=iterations {
            // Come in Java, il primo valore estratto e' quello del logaritmo
            let radius = (-2.0 * (1.0 - random.next_f64()).ln()).sqrt();
            let z = radius * (2.0 * PI * random.next_f64()).cos();
            let weekly = 1.0 + WEEKLY_AMPLITUDE * (2.0 * PI * f64::from(i % 7) / 7.0).sin();
            let demand = base * (SIGMA * z - MEAN_CORRECTION).exp() * weekly;

            let delta = demand - mean;
            mean += delta / f64::from(i);
            m2 += delta * (demand - mean);
            if demand > stockout_threshold {
                stockouts += 1;
            }
        }
        let variance = if iterations > 1 {
            m2 / f64::from(iterations - 1)
        } else {
            0.0
        };
        Ok(DemandSimulation {
            iterations,
            expected_daily_demand: scale(mean, 2)?,
            standard_deviation: scale(variance.sqrt(), 2)?,
            stockout_probability: scale(stockouts as f64 / f64::from(iterations), 4)?,
        })
    }
}

/// Come `BigDecimal.valueOf(double)`: parte dalla rappresentazione decimale piu' breve del valore.
fn scale(value: f64, decimals: i64) -> Result<BigDecimal, DomainError> {
    let decimal = BigDecimal::from_str(&value.to_string()).map_err(DomainError::infrastructure)?;
    Ok(decimal.with_scale_round(decimals, RoundingMode::HalfUp))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate(category: &str, iterations: i32) -> DemandSimulation {
        MonteCarloDemandSimulator
            .simulate(category, iterations)
            .unwrap()
    }

    fn decimal(value: &str) -> BigDecimal {
        value.parse().unwrap()
    }

    #[test]
    fn same_input_gives_same_result() {
        assert_eq!(
            simulate("peripherals", 50_000),
            simulate("peripherals", 50_000)
        );
    }

    #[test]
    fn category_is_case_insensitive() {
        assert_eq!(
            simulate("Peripherals", 10_000),
            simulate("peripherals", 10_000)
        );
    }

    #[test]
    fn different_categories_give_different_results() {
        assert_ne!(
            simulate("peripherals", 10_000).expected_daily_demand,
            simulate("displays", 10_000).expected_daily_demand
        );
    }

    #[test]
    fn results_are_in_the_expected_range() {
        let result = simulate("peripherals", 200_000);
        assert_eq!(result.iterations, 200_000);
        // base tra 50 e 99, media lognormale corretta e stagionalita' a media ~1
        assert!(result.expected_daily_demand > decimal("45"));
        assert!(result.expected_daily_demand < decimal("110"));
        assert!(result.standard_deviation > decimal("0"));
        assert!(result.stockout_probability > decimal("0"));
        assert!(result.stockout_probability < decimal("0.2"));
        assert_eq!(result.expected_daily_demand.fractional_digit_count(), 2);
        assert_eq!(result.stockout_probability.fractional_digit_count(), 4);
    }

    #[test]
    fn rejects_non_positive_iterations() {
        let result = MonteCarloDemandSimulator.simulate("peripherals", 0);
        assert!(matches!(result, Err(DomainError::InvalidArgument(_))));
    }

    /// Valori ottenuti eseguendo la classe Java originale.
    #[test]
    fn matches_the_java_implementation() {
        for (category, iterations, mean, deviation, stockout) in [
            ("peripherals", 1, "132.24", "0.00", "0.0000"),
            ("peripherals", 1_000, "98.59", "27.05", "0.0450"),
            ("peripherals", 100_000, "98.88", "27.34", "0.0512"),
            ("audio", 1, "64.73", "0.00", "0.0000"),
            ("audio", 1_000, "50.25", "13.74", "0.0530"),
            ("audio", 100_000, "49.97", "13.86", "0.0525"),
            ("Caffè", 1_000, "72.09", "19.52", "0.0480"),
            ("Caffè", 100_000, "71.94", "19.89", "0.0508"),
            ("vuota-1", 100_000, "72.95", "20.19", "0.0512"),
        ] {
            let result = simulate(category, iterations);
            let actual = [
                result.expected_daily_demand,
                result.standard_deviation,
                result.stockout_probability,
            ];
            let expected = [mean, deviation, stockout].map(decimal);
            assert_eq!(actual, expected, "{category} {iterations}");
        }
    }
}

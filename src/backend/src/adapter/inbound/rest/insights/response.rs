use bigdecimal::BigDecimal;
use serde::Serialize;
use utoipa::ToSchema;

use crate::adapter::decimal;

/// Statistiche lette dal database e simulazione della domanda, calcolate in parallelo
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInsightsResponse {
    #[schema(example = "peripherals")]
    pub category: String,
    pub statistics: Statistics,
    pub demand_simulation: DemandSimulation,
    pub timings: Timings,
}

/// Aggregati dei prodotti della categoria (prezzi null se vuota)
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = CategoryStatistics)]
pub struct Statistics {
    #[schema(example = 12)]
    pub product_count: i64,
    #[schema(example = 10)]
    pub active_count: i64,
    #[serde(with = "decimal::option")]
    #[schema(value_type = Option<f64>, example = 42.50)]
    pub average_price: Option<BigDecimal>,
    #[serde(with = "decimal::option")]
    #[schema(value_type = Option<f64>, example = 4.90)]
    pub min_price: Option<BigDecimal>,
    #[serde(with = "decimal::option")]
    #[schema(value_type = Option<f64>, example = 199.00)]
    pub max_price: Option<BigDecimal>,
    #[schema(example = 340)]
    pub total_stock: i64,
}

/// Esito della simulazione Monte Carlo della domanda giornaliera
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DemandSimulation {
    #[schema(example = 1_000_000)]
    pub iterations: i32,
    #[serde(with = "decimal")]
    #[schema(value_type = f64, example = 73.02)]
    pub expected_daily_demand: BigDecimal,
    #[serde(with = "decimal")]
    #[schema(value_type = f64, example = 19.44)]
    pub standard_deviation: BigDecimal,
    #[serde(with = "decimal")]
    #[schema(value_type = f64, example = 0.0617)]
    pub stockout_probability: BigDecimal,
}

/// Durata dei due task e dell'attesa complessiva, in millisecondi
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = InsightsTimings)]
pub struct Timings {
    #[schema(example = 8)]
    pub statistics_millis: i64,
    #[schema(example = 95)]
    pub simulation_millis: i64,
    #[schema(example = 96)]
    pub total_millis: i64,
}

use bigdecimal::BigDecimal;

/// Insight di categoria: due calcoli paralleli aggregati.
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryInsightsResult {
    pub category: String,
    pub statistics: Statistics,
    pub demand_simulation: Simulation,
    pub timings: Timings,
}

/// Aggregati dei prodotti della categoria; prezzi `None` se vuota.
#[derive(Debug, Clone, PartialEq)]
pub struct Statistics {
    pub product_count: i64,
    pub active_count: i64,
    pub average_price: Option<BigDecimal>,
    pub min_price: Option<BigDecimal>,
    pub max_price: Option<BigDecimal>,
    pub total_stock: i64,
}

/// Esito della simulazione della domanda.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    pub iterations: i32,
    pub expected_daily_demand: BigDecimal,
    pub standard_deviation: BigDecimal,
    pub stockout_probability: BigDecimal,
}

/// Durata dei due task e dell'attesa complessiva, in millisecondi.
#[derive(Debug, Clone, PartialEq)]
pub struct Timings {
    pub statistics_millis: i64,
    pub simulation_millis: i64,
    pub total_millis: i64,
}

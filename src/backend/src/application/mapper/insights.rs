use crate::application::dto::insights::{CategoryInsightsResult, Simulation, Statistics, Timings};
use crate::application::port::outbound::CategoryStatistics;
use crate::application::simulation::DemandSimulation;

/// Aggregazione dei due risultati parziali nel DTO di uscita.
pub fn to_result(
    category: String,
    statistics: CategoryStatistics,
    simulation: DemandSimulation,
    timings: Timings,
) -> CategoryInsightsResult {
    CategoryInsightsResult {
        category,
        statistics: Statistics {
            product_count: statistics.product_count,
            active_count: statistics.active_count,
            average_price: statistics.average_price,
            min_price: statistics.min_price,
            max_price: statistics.max_price,
            total_stock: statistics.total_stock,
        },
        demand_simulation: Simulation {
            iterations: simulation.iterations,
            expected_daily_demand: simulation.expected_daily_demand,
            standard_deviation: simulation.standard_deviation,
            stockout_probability: simulation.stockout_probability,
        },
        timings,
    }
}

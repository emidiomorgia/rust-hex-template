//! Contratto HTTP <-> contratto dell'application layer (`CategoryInsightsRestMapper`).

use super::request::GetCategoryInsightsRequest;
use super::response::{CategoryInsightsResponse, DemandSimulation, Statistics, Timings};
use crate::adapter::text::trim;
use crate::application::dto::insights::CategoryInsightsResult;
use crate::application::query::insights::GetCategoryInsightsQuery;

pub fn to_query(request: &GetCategoryInsightsRequest) -> GetCategoryInsightsQuery {
    GetCategoryInsightsQuery {
        category: trim(&request.category),
        simulations: request.simulations,
    }
}

pub fn to_response(result: CategoryInsightsResult) -> CategoryInsightsResponse {
    CategoryInsightsResponse {
        category: result.category,
        statistics: Statistics {
            product_count: result.statistics.product_count,
            active_count: result.statistics.active_count,
            average_price: result.statistics.average_price,
            min_price: result.statistics.min_price,
            max_price: result.statistics.max_price,
            total_stock: result.statistics.total_stock,
        },
        demand_simulation: DemandSimulation {
            iterations: result.demand_simulation.iterations,
            expected_daily_demand: result.demand_simulation.expected_daily_demand,
            standard_deviation: result.demand_simulation.standard_deviation,
            stockout_probability: result.demand_simulation.stockout_probability,
        },
        timings: Timings {
            statistics_millis: result.timings.statistics_millis,
            simulation_millis: result.timings.simulation_millis,
            total_millis: result.timings.total_millis,
        },
    }
}

#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;

    use super::*;
    use crate::application::dto::insights;

    fn decimal(value: &str) -> BigDecimal {
        value.parse().unwrap()
    }

    #[test]
    fn request_to_query_trims_category() {
        let query = to_query(&GetCategoryInsightsRequest {
            category: "  peripherals ".into(),
            simulations: 5_000,
        });
        assert_eq!(query.category, "peripherals");
        assert_eq!(query.simulations, 5_000);
    }

    #[test]
    fn result_to_response_copies_all_sections() {
        let response = to_response(CategoryInsightsResult {
            category: "peripherals".into(),
            statistics: insights::Statistics {
                product_count: 2,
                active_count: 1,
                average_price: Some(decimal("15.00")),
                min_price: Some(decimal("10.00")),
                max_price: Some(decimal("20.00")),
                total_stock: 8,
            },
            demand_simulation: insights::Simulation {
                iterations: 1_000,
                expected_daily_demand: decimal("60.00"),
                standard_deviation: decimal("12.00"),
                stockout_probability: decimal("0.0500"),
            },
            timings: insights::Timings {
                statistics_millis: 5,
                simulation_millis: 40,
                total_millis: 41,
            },
        });
        assert_eq!(response.category, "peripherals");
        assert_eq!(response.statistics.product_count, 2);
        assert_eq!(response.statistics.active_count, 1);
        assert_eq!(response.statistics.average_price, Some(decimal("15.00")));
        assert_eq!(response.statistics.total_stock, 8);
        assert_eq!(response.demand_simulation.iterations, 1_000);
        assert_eq!(
            response.demand_simulation.stockout_probability,
            decimal("0.0500")
        );
        assert_eq!(response.timings.statistics_millis, 5);
        assert_eq!(response.timings.simulation_millis, 40);
        assert_eq!(response.timings.total_millis, 41);
    }

    #[test]
    fn empty_category_keeps_null_prices() {
        let response = to_response(CategoryInsightsResult {
            category: "vuota".into(),
            statistics: insights::Statistics {
                product_count: 0,
                active_count: 0,
                average_price: None,
                min_price: None,
                max_price: None,
                total_stock: 0,
            },
            demand_simulation: insights::Simulation {
                iterations: 1_000,
                expected_daily_demand: decimal("1"),
                standard_deviation: decimal("1"),
                stockout_probability: decimal("0"),
            },
            timings: insights::Timings {
                statistics_millis: 1,
                simulation_millis: 1,
                total_millis: 1,
            },
        });
        assert_eq!(response.statistics.product_count, 0);
        assert_eq!(response.statistics.average_price, None);
    }
}

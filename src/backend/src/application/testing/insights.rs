use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;

use async_trait::async_trait;
use bigdecimal::BigDecimal;
use futures::future::BoxFuture;
use thiserror::Error;

use crate::application::exception::ApplicationError;
use crate::application::executor::{Executor, Task};
use crate::application::port::outbound::reactive::ReactiveCategoryStatisticsReader;
use crate::application::port::outbound::{CategoryStatistics, CategoryStatisticsReader};
use crate::application::query::insights::GetCategoryInsightsQuery;
use crate::application::simulation::{DemandSimulation, DemandSimulator};
use crate::domain::exception::DomainError;

pub struct FakeReader<F>(pub F);

impl<F> CategoryStatisticsReader for FakeReader<F>
where
    F: Fn(&str) -> Result<CategoryStatistics, DomainError> + Send + Sync,
{
    fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError> {
        (self.0)(category)
    }
}

pub struct FakeReactiveReader<F>(pub F);

#[async_trait]
impl<F> ReactiveCategoryStatisticsReader for FakeReactiveReader<F>
where
    F: Fn(&str) -> BoxFuture<'static, Result<CategoryStatistics, DomainError>> + Send + Sync,
{
    async fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError> {
        (self.0)(category).await
    }
}

pub struct FakeSimulator<F>(pub F);

impl<F> DemandSimulator for FakeSimulator<F>
where
    F: Fn(&str, i32) -> Result<DemandSimulation, DomainError> + Send + Sync,
{
    fn simulate(&self, category: &str, iterations: i32) -> Result<DemandSimulation, DomainError> {
        (self.0)(category, iterations)
    }
}

/// Equivalente di `Executors.newSingleThreadExecutor` con un thread dal nome noto.
pub struct SingleThreadExecutor(Mutex<mpsc::Sender<Task>>);

impl SingleThreadExecutor {
    pub fn new(name: &str) -> Self {
        let (sender, tasks) = mpsc::channel::<Task>();
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || tasks.into_iter().for_each(|task| task()))
            .unwrap();
        Self(Mutex::new(sender))
    }
}

impl Executor for SingleThreadExecutor {
    fn execute(&self, task: Task) {
        self.0.lock().unwrap().send(task).unwrap();
    }
}

pub fn decimal(value: &str) -> BigDecimal {
    value.parse().unwrap()
}

pub fn stats() -> CategoryStatistics {
    CategoryStatistics {
        product_count: 3,
        active_count: 2,
        average_price: Some(decimal("20.00")),
        min_price: Some(decimal("10.00")),
        max_price: Some(decimal("30.00")),
        total_stock: 15,
    }
}

pub fn simulation() -> DemandSimulation {
    DemandSimulation {
        iterations: 1_000,
        expected_daily_demand: decimal("70.12"),
        standard_deviation: decimal("18.50"),
        stockout_probability: decimal("0.0600"),
    }
}

pub fn query() -> GetCategoryInsightsQuery {
    GetCategoryInsightsQuery {
        category: "peripherals".into(),
        simulations: 1_000,
    }
}

/// Errore riconoscibile: verifica che arrivi al chiamante senza essere sostituito.
#[derive(Debug, Error)]
#[error("{0}")]
struct Marker(&'static str);

pub fn failure(message: &'static str) -> DomainError {
    DomainError::infrastructure(Marker(message))
}

pub fn assert_failure(error: ApplicationError, message: &str) {
    let ApplicationError::Domain(DomainError::Infrastructure(source)) = error else {
        panic!("errore inatteso: {error}");
    };
    assert_eq!(source.downcast_ref::<Marker>().unwrap().0, message);
}

/// Timeout di 100 ms sulla categoria di `query()`.
pub fn assert_timeout(error: ApplicationError) {
    assert!(error.to_string().contains("100 ms"));
    let ApplicationError::InsightsTimeout { category, timeout } = error else {
        panic!("errore inatteso: {error}");
    };
    assert_eq!(category, "peripherals");
    assert_eq!(timeout, Duration::from_millis(100));
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::oneshot;
use tokio::time;

use crate::application::dto::insights::{CategoryInsightsResult, Timings};
use crate::application::exception::ApplicationError;
use crate::application::executor::Executor;
use crate::application::mapper::insights::to_result;
use crate::application::port::inbound::reactive::ReactiveCategoryInsightsUseCase;
use crate::application::port::outbound::reactive::ReactiveCategoryStatisticsReader;
use crate::application::query::insights::GetCategoryInsightsQuery;
use crate::application::simulation::{DemandSimulation, DemandSimulator};
use crate::domain::exception::DomainError;

/// Versione reattiva di `CategoryInsightsApplicationService`.
///
/// ```text
///            ┌─► ReactiveCategoryStatisticsReader  (I/O non bloccante: nessun thread occupato) ─┐
///  richiesta ┤                                                                                 ├─► try_join! ─► result
///            └─► cpu-executor : DemandSimulator    (CPU bound)                                ─┘
/// ```
///
/// - la query non ha bisogno di un executor: il driver invia la richiesta e libera il thread;
/// - solo il calcolo, che bloccherebbe il runtime, passa al pool CPU, non tutto l'endpoint;
/// - nessun thread resta in attesa e il timeout avvolge la combinazione;
/// - e' tutto lazy: nulla parte finche' qualcuno non attende la future.
///
/// Stesso limite sulla cancellazione: un calcolo gia' in esecuzione sul pool CPU arriva alla fine.
pub struct ReactiveCategoryInsightsApplicationService {
    statistics_reader: Arc<dyn ReactiveCategoryStatisticsReader>,
    demand_simulator: Arc<dyn DemandSimulator>,
    cpu_executor: Arc<dyn Executor>,
    timeout: Duration,
}

impl ReactiveCategoryInsightsApplicationService {
    pub fn new(
        statistics_reader: Arc<dyn ReactiveCategoryStatisticsReader>,
        demand_simulator: Arc<dyn DemandSimulator>,
        cpu_executor: Arc<dyn Executor>,
        timeout: Duration,
    ) -> Self {
        Self {
            statistics_reader,
            demand_simulator,
            cpu_executor,
            timeout,
        }
    }

    /// Esegue la simulazione sul pool CPU e ne attende l'esito senza occupare il thread.
    async fn simulate(
        &self,
        category: &str,
        iterations: i32,
    ) -> Result<DemandSimulation, DomainError> {
        let (sender, result) = oneshot::channel();
        let simulator = Arc::clone(&self.demand_simulator);
        let category = category.to_owned();
        self.cpu_executor.execute(Box::new(move || {
            // Se la richiesta e' gia' fallita o scaduta, un calcolo ancora in coda non parte
            if !sender.is_closed() {
                let _ = sender.send(simulator.simulate(&category, iterations));
            }
        }));
        // Nessuna risposta: panic del calcolo, gia' registrato dall'executor
        result
            .await
            .map_err(|_| DomainError::IllegalState("Calcolo degli insight fallito".into()))?
    }
}

#[async_trait]
impl ReactiveCategoryInsightsUseCase for ReactiveCategoryInsightsApplicationService {
    async fn get_insights(
        &self,
        query: GetCategoryInsightsQuery,
    ) -> Result<CategoryInsightsResult, ApplicationError> {
        let GetCategoryInsightsQuery {
            category,
            simulations,
        } = query;
        let start = Instant::now();
        // I due rami avanzano insieme; il primo errore fa fallire il risultato
        let branches = async {
            tokio::try_join!(
                timed(self.statistics_reader.statistics_for(&category)),
                timed(self.simulate(&category, simulations)),
            )
        };
        let Ok(joined) = time::timeout(self.timeout, branches).await else {
            let timeout = self.timeout;
            return Err(ApplicationError::InsightsTimeout { category, timeout });
        };
        let ((statistics, statistics_millis), (simulation, simulation_millis)) = joined?;
        let timings = Timings {
            statistics_millis,
            simulation_millis,
            total_millis: elapsed_millis(start),
        };
        Ok(to_result(category, statistics, simulation, timings))
    }
}

/// Misura da quando l'operazione parte davvero all'arrivo del risultato.
async fn timed<T>(
    operation: impl Future<Output = Result<T, DomainError>>,
) -> Result<(T, i64), DomainError> {
    let start = Instant::now();
    let value = operation.await?;
    Ok((value, elapsed_millis(start)))
}

fn elapsed_millis(start: Instant) -> i64 {
    start.elapsed().as_millis() as i64
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

    use futures::FutureExt;
    use futures::future::BoxFuture;
    use tokio::sync::Notify;

    use super::*;
    use crate::application::port::outbound::CategoryStatistics;
    use crate::application::testing::insights::*;

    const TIMEOUT: Duration = Duration::from_secs(5);

    type Statistics = BoxFuture<'static, Result<CategoryStatistics, DomainError>>;

    fn service(
        reader: impl Fn(&str) -> Statistics + Send + Sync + 'static,
        simulator: impl Fn(&str, i32) -> Result<DemandSimulation, DomainError> + Send + Sync + 'static,
        timeout: Duration,
    ) -> ReactiveCategoryInsightsApplicationService {
        ReactiveCategoryInsightsApplicationService::new(
            Arc::new(FakeReactiveReader(reader)),
            Arc::new(FakeSimulator(simulator)),
            Arc::new(SingleThreadExecutor::new("test-cpu")),
            timeout,
        )
    }

    fn ready_stats() -> Statistics {
        async { Ok(stats()) }.boxed()
    }

    #[tokio::test]
    async fn aggregates_statistics_and_simulation() {
        let service = service(|_| ready_stats(), |_, _| Ok(simulation()), TIMEOUT);
        let result = service.get_insights(query()).await.unwrap();
        assert_eq!(result.category, "peripherals");
        assert_eq!(result.statistics.product_count, 3);
        assert_eq!(result.statistics.average_price, Some(decimal("20.00")));
        assert_eq!(result.demand_simulation.iterations, 1_000);
        assert!(result.timings.total_millis >= 0);
    }

    #[tokio::test]
    async fn is_lazy_until_subscription() {
        let calls = Arc::new(AtomicUsize::new(0));
        let reader_calls = calls.clone();
        let service = service(
            move |_| {
                reader_calls.fetch_add(1, Ordering::SeqCst);
                ready_stats()
            },
            |_, _| Ok(simulation()),
            TIMEOUT,
        );
        let pending = service.get_insights(query());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        pending.await.unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn simulation_runs_on_the_cpu_executor() {
        let name = Arc::new(Mutex::new(None));
        let simulator_name = name.clone();
        let service = service(
            |_| ready_stats(),
            move |_, _| {
                *simulator_name.lock().unwrap() = thread::current().name().map(str::to_owned);
                Ok(simulation())
            },
            TIMEOUT,
        );
        service.get_insights(query()).await.unwrap();
        assert_eq!(name.lock().unwrap().as_deref(), Some("test-cpu"));
    }

    #[tokio::test]
    async fn both_branches_run_in_parallel() {
        // Il reader completa solo a simulazione partita: in sequenza (reader prima) andrebbe in timeout.
        let simulation_started = Arc::new(Notify::new());
        let reader_signal = simulation_started.clone();
        let service = service(
            move |_| {
                let signal = reader_signal.clone();
                async move {
                    signal.notified().await;
                    Ok(stats())
                }
                .boxed()
            },
            move |_, _| {
                simulation_started.notify_one();
                Ok(simulation())
            },
            Duration::from_secs(2),
        );
        let result = service.get_insights(query()).await.unwrap();
        assert_eq!(result.statistics.product_count, 3);
    }

    #[tokio::test]
    async fn total_time_is_close_to_the_slowest_branch_not_to_the_sum() {
        let service = service(
            |_| {
                async {
                    time::sleep(Duration::from_millis(300)).await;
                    Ok(stats())
                }
                .boxed()
            },
            |_, _| {
                thread::sleep(Duration::from_millis(300));
                Ok(simulation())
            },
            TIMEOUT,
        );
        let timings = service.get_insights(query()).await.unwrap().timings;
        assert!(timings.statistics_millis >= 300);
        assert!(timings.simulation_millis >= 300);
        let total = timings.total_millis;
        assert!(total < 550, "totale {total} ms: i rami non sono paralleli");
    }

    #[tokio::test]
    async fn reader_failure_is_propagated_unchanged() {
        let service = service(
            |_| async { Err(failure("database non raggiungibile")) }.boxed(),
            |_, _| Ok(simulation()),
            TIMEOUT,
        );
        let error = service.get_insights(query()).await.unwrap_err();
        assert_failure(error, "database non raggiungibile");
    }

    #[tokio::test]
    async fn simulator_failure_is_propagated_unchanged() {
        let service = service(|_| ready_stats(), |_, _| Err(failure("overflow")), TIMEOUT);
        let error = service.get_insights(query()).await.unwrap_err();
        assert_failure(error, "overflow");
    }

    #[tokio::test]
    async fn slow_branch_raises_timeout() {
        let service = service(
            |_| ready_stats(),
            |_, _| {
                thread::sleep(Duration::from_secs(2));
                Ok(simulation())
            },
            Duration::from_millis(100),
        );
        assert_timeout(service.get_insights(query()).await.unwrap_err());
    }
}

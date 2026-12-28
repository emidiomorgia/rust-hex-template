use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::application::dto::insights::{CategoryInsightsResult, Timings};
use crate::application::exception::ApplicationError;
use crate::application::executor::Executor;
use crate::application::mapper::insights::to_result;
use crate::application::port::inbound::CategoryInsightsUseCase;
use crate::application::port::outbound::{CategoryStatistics, CategoryStatisticsReader};
use crate::application::query::insights::GetCategoryInsightsQuery;
use crate::application::simulation::{DemandSimulation, DemandSimulator};
use crate::domain::exception::DomainError;

/// Application service del terzo use case: fork/join di due operazioni indipendenti.
///
/// ```text
///            ┌─► db-executor  : CategoryStatisticsReader (I/O bound)  ─┐
///  richiesta ┤                                                          ├─► aggregazione ─► result
///            └─► cpu-executor : DemandSimulator        (CPU bound)    ─┘
/// ```
///
/// Le due operazioni partono insieme; il thread della richiesta attende entrambe, con scadenza, su un
/// canale. Ognuna gira sul pool adatto: un calcolo pesante non toglie thread alle query ne' alle
/// richieste HTTP. Quali pool usare lo decide `config`.
///
/// Limite, come nell'originale: se un task fallisce o scade il timeout, l'altro non parte se era ancora in
/// coda, ma se era gia' in corso arriva alla fine a vuoto.
pub struct CategoryInsightsApplicationService {
    statistics_reader: Arc<dyn CategoryStatisticsReader>,
    demand_simulator: Arc<dyn DemandSimulator>,
    db_executor: Arc<dyn Executor>,
    cpu_executor: Arc<dyn Executor>,
    timeout: Duration,
}

struct Timed<T> {
    value: T,
    millis: i64,
}

enum Completed {
    Statistics(Timed<CategoryStatistics>),
    Simulation(Timed<DemandSimulation>),
}

type Outcome = Result<Completed, DomainError>;

impl CategoryInsightsApplicationService {
    pub fn new(
        statistics_reader: Arc<dyn CategoryStatisticsReader>,
        demand_simulator: Arc<dyn DemandSimulator>,
        db_executor: Arc<dyn Executor>,
        cpu_executor: Arc<dyn Executor>,
        timeout: Duration,
    ) -> Self {
        Self {
            statistics_reader,
            demand_simulator,
            db_executor,
            cpu_executor,
            timeout,
        }
    }
}

impl CategoryInsightsUseCase for CategoryInsightsApplicationService {
    fn get_insights(
        &self,
        query: GetCategoryInsightsQuery,
    ) -> Result<CategoryInsightsResult, ApplicationError> {
        let GetCategoryInsightsQuery {
            category,
            simulations,
        } = query;
        let start = Instant::now();
        let request = Request::default();
        let (sender, results) = mpsc::channel::<Outcome>();

        // fork: i due task partono subito, ognuno sul proprio executor
        let reader = Arc::clone(&self.statistics_reader);
        let task_category = category.clone();
        request.fork(&*self.db_executor, sender.clone(), move || {
            timed(|| reader.statistics_for(&task_category)).map(Completed::Statistics)
        });
        let simulator = Arc::clone(&self.demand_simulator);
        let task_category = category.clone();
        request.fork(&*self.cpu_executor, sender, move || {
            timed(|| simulator.simulate(&task_category, simulations)).map(Completed::Simulation)
        });

        // join: attesa di entrambi, con scadenza; il primo errore interrompe l'attesa
        let (mut statistics, mut simulation) = (None, None);
        loop {
            let remaining = self.timeout.saturating_sub(start.elapsed());
            match results.recv_timeout(remaining) {
                Ok(outcome) => match outcome? {
                    Completed::Statistics(value) => statistics = Some(value),
                    Completed::Simulation(value) => simulation = Some(value),
                },
                Err(RecvTimeoutError::Timeout) => {
                    let timeout = self.timeout;
                    return Err(ApplicationError::InsightsTimeout { category, timeout });
                }
                // Un task e' terminato senza rispondere: panic, gia' registrato dall'executor
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(
                        DomainError::IllegalState("Calcolo degli insight fallito".into()).into(),
                    );
                }
            }
            if let (Some(_), Some(_)) = (&statistics, &simulation) {
                break;
            }
        }
        let (Some(statistics), Some(simulation)) = (statistics, simulation) else {
            unreachable!("il ciclo termina solo con entrambi i risultati");
        };
        let timings = Timings {
            statistics_millis: statistics.millis,
            simulation_millis: simulation.millis,
            total_millis: elapsed_millis(start),
        };
        Ok(to_result(
            category,
            statistics.value,
            simulation.value,
            timings,
        ))
    }
}

/// Richiesta in corso: quando viene rilasciata, i task ancora in coda non partono piu'.
#[derive(Default)]
struct Request {
    abandoned: Arc<AtomicBool>,
}

impl Request {
    fn fork(
        &self,
        executor: &dyn Executor,
        sender: mpsc::Sender<Outcome>,
        work: impl FnOnce() -> Outcome + Send + 'static,
    ) {
        let abandoned = Arc::clone(&self.abandoned);
        executor.execute(Box::new(move || {
            if !abandoned.load(Ordering::Relaxed) {
                // Il ricevente puo' non esserci piu' (timeout o errore dell'altro task)
                let _ = sender.send(work());
            }
        }));
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        self.abandoned.store(true, Ordering::Relaxed);
    }
}

fn timed<T>(task: impl FnOnce() -> Result<T, DomainError>) -> Result<Timed<T>, DomainError> {
    let start = Instant::now();
    let value = task()?;
    Ok(Timed {
        value,
        millis: elapsed_millis(start),
    })
}

fn elapsed_millis(start: Instant) -> i64 {
    start.elapsed().as_millis() as i64
}

#[cfg(test)]
mod tests {
    use std::sync::{Barrier, Mutex};
    use std::thread;

    use super::*;
    use crate::application::testing::insights::*;

    const TIMEOUT: Duration = Duration::from_secs(5);

    fn service(
        reader: impl Fn(&str) -> Result<CategoryStatistics, DomainError> + Send + Sync + 'static,
        simulator: impl Fn(&str, i32) -> Result<DemandSimulation, DomainError> + Send + Sync + 'static,
        timeout: Duration,
    ) -> CategoryInsightsApplicationService {
        CategoryInsightsApplicationService::new(
            Arc::new(FakeReader(reader)),
            Arc::new(FakeSimulator(simulator)),
            Arc::new(SingleThreadExecutor::new("test-db")),
            Arc::new(SingleThreadExecutor::new("test-cpu")),
            timeout,
        )
    }

    #[test]
    fn aggregates_statistics_and_simulation() {
        let service = service(|_| Ok(stats()), |_, _| Ok(simulation()), TIMEOUT);
        let result = service.get_insights(query()).unwrap();
        assert_eq!(result.category, "peripherals");
        assert_eq!(result.statistics.product_count, 3);
        assert_eq!(result.statistics.active_count, 2);
        assert_eq!(result.statistics.average_price, Some(decimal("20.00")));
        assert_eq!(result.statistics.total_stock, 15);
        assert_eq!(result.demand_simulation.iterations, 1_000);
        assert_eq!(
            result.demand_simulation.expected_daily_demand,
            decimal("70.12")
        );
        assert!(result.timings.total_millis >= 0);
    }

    #[test]
    fn passes_query_parameters_to_both_operations() {
        let service = service(
            |category| {
                assert_eq!(category, "peripherals");
                Ok(stats())
            },
            |category, iterations| {
                assert_eq!(category, "peripherals");
                assert_eq!(iterations, 1_000);
                Ok(simulation())
            },
            TIMEOUT,
        );
        service.get_insights(query()).unwrap();
    }

    #[test]
    fn runs_the_two_operations_in_parallel_on_their_own_executors() {
        // Ogni task aspetta che anche l'altro sia partito: in sequenza scatterebbe il timeout.
        let both_started = Arc::new(Barrier::new(2));
        let threads = Arc::new(Mutex::new([None, None]));
        let started = {
            let (both_started, threads) = (both_started.clone(), threads.clone());
            move |index: usize| {
                threads.lock().unwrap()[index] = thread::current().name().map(str::to_owned);
                both_started.wait();
            }
        };
        let simulator_started = started.clone();
        let service = service(
            move |_| {
                started(0);
                Ok(stats())
            },
            move |_, _| {
                simulator_started(1);
                Ok(simulation())
            },
            Duration::from_secs(2),
        );
        service.get_insights(query()).unwrap();
        let threads = threads.lock().unwrap();
        assert_eq!(threads[0].as_deref(), Some("test-db"));
        assert_eq!(threads[1].as_deref(), Some("test-cpu"));
    }

    #[test]
    fn total_time_is_close_to_the_slowest_task_not_to_the_sum() {
        let service = service(
            |_| {
                thread::sleep(Duration::from_millis(300));
                Ok(stats())
            },
            |_, _| {
                thread::sleep(Duration::from_millis(300));
                Ok(simulation())
            },
            TIMEOUT,
        );
        let timings = service.get_insights(query()).unwrap().timings;
        assert!(timings.statistics_millis >= 300);
        assert!(timings.simulation_millis >= 300);
        let total = timings.total_millis;
        assert!(total < 550, "totale {total} ms: i task non sono paralleli");
    }

    #[test]
    fn reader_failure_is_propagated_unchanged() {
        let service = service(
            |_| Err(failure("database non raggiungibile")),
            |_, _| Ok(simulation()),
            TIMEOUT,
        );
        let error = service.get_insights(query()).unwrap_err();
        assert_failure(error, "database non raggiungibile");
    }

    #[test]
    fn simulator_failure_is_propagated_unchanged() {
        let service = service(|_| Ok(stats()), |_, _| Err(failure("overflow")), TIMEOUT);
        let error = service.get_insights(query()).unwrap_err();
        assert_failure(error, "overflow");
    }

    #[test]
    fn slow_operation_raises_timeout() {
        let service = service(
            |_| Ok(stats()),
            |_, _| {
                thread::sleep(Duration::from_secs(2));
                Ok(simulation())
            },
            Duration::from_millis(100),
        );
        assert_timeout(service.get_insights(query()).unwrap_err());
    }
}

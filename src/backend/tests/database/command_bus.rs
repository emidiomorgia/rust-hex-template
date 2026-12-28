//! Porting di `CdiCommandBusTest`: garanzie del bus con la transazione reale. Handler su altri thread, ma nella
//! stessa transazione; un solo commit alla fine; rollback se fallisce un handler qualsiasi.

use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use catalog::adapter::outbound::bus::memory::InMemoryCommandBus;
use catalog::adapter::outbound::persistence::postgres::diesel::DieselTransaction;
use catalog::application::cqs::{
    Command, CommandBus, CommandHandler, DomainEventHandler, UnitOfWork, UnitOfWorkFactory,
};
use catalog::application::port::outbound::{TransactionOutcome, TransactionSynchronizations};
use catalog::domain::exception::DomainError;
use catalog::domain::shared::{AggregateRoot, DomainEvent, PendingEvents};
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::BigInt;
use thiserror::Error;

use crate::support::diesel_pool;

#[derive(Debug, Error)]
#[error("boom")]
struct Boom;

#[derive(Debug, Clone)]
struct Step {
    name: String,
    transaction: i64,
    thread: ThreadId,
}

#[derive(Debug, Clone, Copy)]
struct Start {
    events: i32,
    fail_at: i32,
}

impl Command for Start {
    type Response = &'static str;
}

struct Unhandled;

impl Command for Unhandled {
    type Response = ();
}

#[derive(Debug)]
struct Chained {
    index: i32,
    origin: Start,
}

impl DomainEvent for Chained {
    fn occurred_at(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[derive(Default)]
struct Source(PendingEvents);

impl AggregateRoot for Source {
    fn pending_events(&mut self) -> &mut PendingEvents {
        &mut self.0
    }
}

/// Unit of work di prova sulla transazione Diesel vera.
struct TestUnitOfWork {
    transaction: Arc<DieselTransaction>,
    events: Mutex<Vec<Box<dyn DomainEvent>>>,
}

impl UnitOfWork for TestUnitOfWork {
    fn next_event(&self) -> Option<Box<dyn DomainEvent>> {
        self.events.lock().unwrap().pop()
    }

    fn commit(&self) -> Result<(), DomainError> {
        self.transaction.commit()
    }
}

struct Factory;

impl UnitOfWorkFactory<TestUnitOfWork> for Factory {
    fn begin(&self) -> Result<Arc<TestUnitOfWork>, DomainError> {
        Ok(Arc::new(TestUnitOfWork {
            transaction: DieselTransaction::begin(&diesel_pool())?,
            events: Mutex::default(),
        }))
    }
}

#[derive(Default)]
struct Probe {
    steps: Mutex<Vec<Step>>,
    outcomes: Arc<Mutex<Vec<TransactionOutcome>>>,
}

#[derive(QueryableByName)]
struct TransactionId {
    #[diesel(sql_type = BigInt)]
    id: i64,
}

impl Probe {
    fn step(
        &self,
        name: String,
        index: i32,
        origin: Start,
        unit_of_work: &TestUnitOfWork,
    ) -> Result<(), DomainError> {
        let transaction = unit_of_work.transaction.with(|connection| {
            diesel::sql_query("SELECT txid_current() AS id")
                .get_result::<TransactionId>(connection)
                .map_err(DomainError::infrastructure)
        })?;
        self.steps.lock().unwrap().push(Step {
            name,
            transaction: transaction.id,
            thread: thread::current().id(),
        });
        if index == origin.fail_at {
            return Err(DomainError::infrastructure(Boom));
        }
        if index < origin.events {
            let mut source = Source::default();
            source.0.register(Chained {
                index: index + 1,
                origin,
            });
            let events = source.pull_domain_events();
            unit_of_work.events.lock().unwrap().extend(events);
        }
        Ok(())
    }

    fn steps(&self) -> Vec<Step> {
        self.steps.lock().unwrap().clone()
    }

    fn outcomes(&self) -> Vec<TransactionOutcome> {
        self.outcomes.lock().unwrap().clone()
    }
}

impl CommandHandler<Start, TestUnitOfWork> for Probe {
    fn handle(&self, command: Start, tx: &TestUnitOfWork) -> Result<&'static str, DomainError> {
        let outcomes = self.outcomes.clone();
        tx.transaction.register(Box::new(move |outcome| {
            outcomes.lock().unwrap().push(outcome)
        }));
        self.step("command".into(), 0, command, tx)?;
        Ok("ok")
    }
}

impl DomainEventHandler<Chained, TestUnitOfWork> for Probe {
    fn handle(&self, event: &Chained, tx: &TestUnitOfWork) -> Result<(), DomainError> {
        self.step(
            format!("event-{}", event.index),
            event.index,
            event.origin,
            tx,
        )
    }
}

fn bus() -> (Arc<dyn CommandBus>, Arc<Probe>) {
    let probe = Arc::new(Probe::default());
    let bus = InMemoryCommandBus::builder(Arc::new(Factory))
        .command::<Start>(probe.clone())
        .unwrap()
        .event::<Chained>(probe.clone())
        .build();
    (Arc::new(bus), probe)
}

async fn dispatch<C: Command>(
    bus: &dyn CommandBus,
    command: C,
) -> Result<C::Response, DomainError> {
    tokio::time::timeout(Duration::from_secs(10), bus.dispatch(command))
        .await
        .expect("risposta entro 10 secondi")
}

fn distinct_transactions(steps: &[Step]) -> usize {
    let mut ids: Vec<_> = steps.iter().map(|s| s.transaction).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.len()
}

async fn assert_failure(command: Start) -> Vec<Step> {
    let (bus, probe) = bus();
    let error = dispatch(&*bus, command).await.unwrap_err();
    let DomainError::Infrastructure(source) = error else {
        panic!("errore inatteso: {error}");
    };
    assert!(source.is::<Boom>());
    assert_eq!(probe.outcomes(), [TransactionOutcome::RolledBack]);
    probe.steps()
}

#[tokio::test]
async fn command_and_chained_events_share_one_transaction_on_other_threads() {
    let (bus, probe) = bus();
    let command = Start {
        events: 3,
        fail_at: -1,
    };
    assert_eq!(dispatch(&*bus, command).await.unwrap(), "ok");
    let steps = probe.steps();
    let names: Vec<_> = steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["command", "event-1", "event-2", "event-3"]);
    assert_eq!(distinct_transactions(&steps), 1);
    assert!(steps.iter().all(|s| s.thread != thread::current().id()));
    // Un solo commit, gia' avvenuto quando la future si completa
    assert_eq!(probe.outcomes(), [TransactionOutcome::Committed]);
}

#[tokio::test]
async fn failure_in_command_handler_rolls_back_and_surfaces_the_original_exception() {
    let steps = assert_failure(Start {
        events: 1,
        fail_at: 0,
    })
    .await;
    assert_eq!(steps.len(), 1);
}

#[tokio::test]
async fn failure_in_a_later_event_handler_rolls_back_everything() {
    let steps = assert_failure(Start {
        events: 3,
        fail_at: 2,
    })
    .await;
    assert_eq!(steps.len(), 3);
}

#[tokio::test]
async fn each_command_has_its_own_transaction() {
    let (bus, probe) = bus();
    let command = Start {
        events: 0,
        fail_at: -1,
    };
    dispatch(&*bus, command).await.unwrap();
    dispatch(&*bus, command).await.unwrap();
    assert_eq!(distinct_transactions(&probe.steps()), 2);
    assert_eq!(probe.outcomes(), [TransactionOutcome::Committed; 2]);
}

#[tokio::test]
async fn command_without_handler_fails() {
    let (bus, _) = bus();
    let error = dispatch(&*bus, Unhandled).await.unwrap_err();
    assert!(matches!(error, DomainError::IllegalState(_)), "{error}");
}

// ---------------------------------------------------------------- test aggiuntivi: compiti del framework in Java

#[tokio::test]
async fn second_handler_for_the_same_command_is_rejected_at_startup() {
    let probe = Arc::new(Probe::default());
    let builder = InMemoryCommandBus::builder(Arc::new(Factory))
        .command::<Start>(probe.clone())
        .unwrap();
    assert!(builder.command::<Start>(probe).is_err());
}

struct Panicking;

impl CommandHandler<Start, TestUnitOfWork> for Panicking {
    fn handle(&self, _: Start, tx: &TestUnitOfWork) -> Result<&'static str, DomainError> {
        tx.transaction.with(|_| panic!("bug nell'handler"))
    }
}

#[tokio::test]
async fn panic_in_a_handler_becomes_an_error() {
    let bus: Arc<dyn CommandBus> = Arc::new(
        InMemoryCommandBus::builder(Arc::new(Factory))
            .command::<Start>(Arc::new(Panicking))
            .unwrap()
            .build(),
    );
    let command = Start {
        events: 0,
        fail_at: -1,
    };
    assert!(dispatch(&*bus, command).await.is_err());
}

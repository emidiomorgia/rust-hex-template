//! Handler chiamati direttamente, senza bus. Bus e transazione sono coperti da `tests/database/command_bus.rs`.

use std::any::Any;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{ReservationCommandHandler, ReservationDomainEventHandler};
use crate::application::cqs::{Command, CommandHandler, DomainEventHandler, UnitOfWork};
use crate::application::port::outbound::TransactionSynchronizations;
use crate::application::reservation::command::*;
use crate::application::reservation::port::{
    ReservationIntegrationEvent, ReservationIntegrationEventPublisher,
    ReservationIntegrationEventType as Type, ReservationUnitOfWork,
};
use crate::application::testing::MutableClock;
use crate::application::testing::reservation::InMemoryReservationStore;
use crate::domain::exception::DomainError;
use crate::domain::reservation::event::*;

fn now() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

#[derive(Default)]
struct RecordingPublisher(Mutex<Vec<ReservationIntegrationEvent>>);

impl ReservationIntegrationEventPublisher for RecordingPublisher {
    fn publish(
        &self,
        event: ReservationIntegrationEvent,
        _: Option<&dyn TransactionSynchronizations>,
    ) -> Result<(), DomainError> {
        self.0.lock().unwrap().push(event);
        Ok(())
    }
}

struct Fixture {
    store: InMemoryReservationStore,
    published: Arc<RecordingPublisher>,
    commands: ReservationCommandHandler,
    events: ReservationDomainEventHandler,
}

impl Fixture {
    fn new() -> Self {
        let published = Arc::new(RecordingPublisher::default());
        let clock = Arc::new(MutableClock::new(now()));
        let fixture = Self {
            store: InMemoryReservationStore::default(),
            commands: ReservationCommandHandler::new("0.5".parse().unwrap(), clock),
            events: ReservationDomainEventHandler::new(published.clone()),
            published,
        };
        fixture.handle(register("SKU-1", "Mouse", 100)).unwrap();
        fixture
    }

    fn handle<C: Command>(&self, command: C) -> Result<C::Response, DomainError>
    where
        ReservationCommandHandler: CommandHandler<C, dyn ReservationUnitOfWork>,
    {
        self.commands.handle(command, &self.store)
    }

    fn place(&self, quantity: i32) -> Uuid {
        self.handle(PlaceReservationCommand {
            sku: "SKU-1".into(),
            customer_code: "C1".into(),
            quantity,
            note: Some("nota".into()),
        })
        .unwrap()
    }

    /// Consegna i domain event in coda, come farebbe il bus.
    fn deliver_events(&self) {
        while let Some(event) = self.store.next_event() {
            let any: &dyn Any = &*event;
            if let Some(e) = any.downcast_ref::<ReservationPlaced>() {
                self.events.handle(e, &self.store).unwrap();
            } else if let Some(e) = any.downcast_ref::<ReservationQuantityChanged>() {
                self.events.handle(e, &self.store).unwrap();
            } else if let Some(e) = any.downcast_ref::<ReservationCancelled>() {
                self.events.handle(e, &self.store).unwrap();
            } else {
                panic!("evento inatteso: {event:?}");
            }
        }
    }

    fn allocated(&self) -> i32 {
        self.store.stock_item("SKU-1").unwrap().allocated()
    }

    fn published(&self) -> Vec<ReservationIntegrationEvent> {
        self.published.0.lock().unwrap().clone()
    }
}

fn register(sku: &str, product_name: &str, on_hand: i32) -> RegisterStockItemCommand {
    RegisterStockItemCommand {
        sku: sku.into(),
        product_name: product_name.into(),
        on_hand,
    }
}

#[test]
fn command_changes_only_the_first_aggregate_and_the_event_the_second() {
    let fixture = Fixture::new();
    let id = fixture.place(40);
    assert_eq!(fixture.store.reservation(id).unwrap().quantity(), 40);
    assert_eq!(fixture.allocated(), 0);
    fixture.deliver_events();
    assert_eq!(fixture.allocated(), 40);
    let expected = ReservationIntegrationEvent {
        event_type: Type::Confirmed,
        reservation_id: id,
        sku: "SKU-1".into(),
        customer_code: "C1".into(),
        quantity: 40,
        available: 60,
        occurred_at: now(),
    };
    assert_eq!(fixture.published(), [expected]);
}

#[test]
fn change_and_cancel_realign_the_stock() {
    let fixture = Fixture::new();
    let id = fixture.place(40);
    fixture.deliver_events();

    fixture
        .handle(ChangeReservationCommand {
            id,
            quantity: 50,
            note: None,
        })
        .unwrap();
    fixture.deliver_events();
    assert_eq!(fixture.allocated(), 50);
    assert_eq!(fixture.store.reservation(id).unwrap().note(), None);

    fixture
        .handle(PatchReservationCommand {
            id,
            quantity: Some(10),
            note: None,
        })
        .unwrap();
    fixture.deliver_events();
    assert_eq!(fixture.allocated(), 10);

    fixture.handle(CancelReservationCommand { id }).unwrap();
    fixture.deliver_events();
    assert_eq!(fixture.allocated(), 0);
    assert!(fixture.store.reservation(id).is_none());
    let types: Vec<_> = fixture.published().iter().map(|e| e.event_type).collect();
    assert_eq!(
        types,
        [
            Type::Confirmed,
            Type::Changed,
            Type::Changed,
            Type::Cancelled
        ]
    );
}

#[test]
fn patch_keeps_the_missing_fields() {
    let fixture = Fixture::new();
    let id = fixture.place(5);
    fixture.store.clear_events();
    fixture
        .handle(PatchReservationCommand {
            id,
            quantity: None,
            note: Some("nuova".into()),
        })
        .unwrap();
    let reservation = fixture.store.reservation(id).unwrap();
    assert_eq!(reservation.quantity(), 5);
    assert_eq!(reservation.note(), Some("nuova"));
    assert!(fixture.store.next_event().is_none());
}

#[test]
fn insufficient_stock_publishes_nothing() {
    let fixture = Fixture::new();
    let event = ReservationPlaced {
        reservation_id: Uuid::new_v4(),
        sku: "SKU-1".into(),
        customer_code: "C1".into(),
        quantity: 101,
        occurred_at: now(),
    };
    let result = fixture.events.handle(&event, &fixture.store);
    assert!(matches!(result, Err(DomainError::InsufficientStock { .. })));
    assert!(fixture.published().is_empty());
}

/// "Senza risposta" e' garantito dai tipi: un handler restituisce una risposta oppure un errore.
#[test]
fn missing_or_duplicate_aggregates_are_rejected_without_a_reply() {
    let fixture = Fixture::new();
    let result = fixture.handle(CancelReservationCommand { id: Uuid::new_v4() });
    assert!(matches!(result, Err(DomainError::ReservationNotFound(_))));
    let result = fixture.handle(AdjustStockCommand {
        sku: "NOPE".into(),
        on_hand: 1,
    });
    assert!(matches!(result, Err(DomainError::StockItemNotFound(_))));
    let result = fixture.handle(register("SKU-1", "Altro", 1));
    assert!(matches!(result, Err(DomainError::DuplicateStockItem(_))));
}

#[test]
fn adjust_changes_the_physical_stock() {
    let fixture = Fixture::new();
    fixture
        .handle(AdjustStockCommand {
            sku: "SKU-1".into(),
            on_hand: 7,
        })
        .unwrap();
    assert_eq!(fixture.store.stock_item("SKU-1").unwrap().on_hand(), 7);
}

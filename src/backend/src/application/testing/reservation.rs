use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use uuid::Uuid;

use crate::application::cqs::UnitOfWork;
use crate::application::port::outbound::{TransactionCallback, TransactionSynchronizations};
use crate::application::reservation::port::ReservationUnitOfWork;
use crate::domain::exception::DomainError;
use crate::domain::reservation::{
    StockItem, StockItemRepository, StockReservation, StockReservationRepository,
};
use crate::domain::shared::{AggregateRoot, DomainEvent};

/// Fake in memoria dei due repository e della unit of work; raccoglie i domain event al salvataggio.
#[derive(Default)]
pub struct InMemoryReservationStore {
    reservations: Mutex<HashMap<Uuid, StockReservation>>,
    stock_items: Mutex<HashMap<String, StockItem>>,
    events: Mutex<VecDeque<Box<dyn DomainEvent>>>,
}

impl InMemoryReservationStore {
    pub fn reservation(&self, id: Uuid) -> Option<StockReservation> {
        let reservations = self.reservations.lock().unwrap();
        reservations.get(&id).map(copy_reservation)
    }

    pub fn stock_item(&self, sku: &str) -> Option<StockItem> {
        self.stock_items.lock().unwrap().get(sku).map(copy_item)
    }

    pub fn clear_events(&self) {
        self.events.lock().unwrap().clear();
    }

    fn collect_from(&self, aggregate: &mut impl AggregateRoot) {
        let events = aggregate.pull_domain_events();
        self.events.lock().unwrap().extend(events);
    }
}

impl StockItemRepository for InMemoryReservationStore {
    fn find_by_sku(&self, sku: &str) -> Result<Option<StockItem>, DomainError> {
        Ok(self.stock_item(sku))
    }

    fn save(&self, stock_item: &mut StockItem) -> Result<(), DomainError> {
        let mut items = self.stock_items.lock().unwrap();
        items.insert(stock_item.sku().to_owned(), copy_item(stock_item));
        self.collect_from(stock_item);
        Ok(())
    }
}

impl StockReservationRepository for InMemoryReservationStore {
    fn find_by_id(&self, id: Uuid) -> Result<Option<StockReservation>, DomainError> {
        Ok(self.reservation(id))
    }

    fn sum_reserved_quantity(
        &self,
        sku: &str,
        customer_code: &str,
        excluded_reservation_id: Uuid,
    ) -> Result<i64, DomainError> {
        let reservations = self.reservations.lock().unwrap();
        Ok(reservations
            .values()
            .filter(|r| r.sku() == sku && r.customer_code() == customer_code)
            .filter(|r| r.id() != excluded_reservation_id)
            .map(|r| i64::from(r.quantity()))
            .sum())
    }

    fn save(&self, reservation: &mut StockReservation) -> Result<(), DomainError> {
        let mut reservations = self.reservations.lock().unwrap();
        reservations.insert(reservation.id(), copy_reservation(reservation));
        self.collect_from(reservation);
        Ok(())
    }

    fn delete(&self, reservation: &mut StockReservation) -> Result<(), DomainError> {
        self.reservations.lock().unwrap().remove(&reservation.id());
        self.collect_from(reservation);
        Ok(())
    }
}

impl TransactionSynchronizations for InMemoryReservationStore {
    fn register(&self, _: TransactionCallback) {}
}

impl UnitOfWork for InMemoryReservationStore {
    fn next_event(&self) -> Option<Box<dyn DomainEvent>> {
        self.events.lock().unwrap().pop_front()
    }

    fn commit(&self) -> Result<(), DomainError> {
        Ok(())
    }
}

impl ReservationUnitOfWork for InMemoryReservationStore {
    fn stock_items(&self) -> &dyn StockItemRepository {
        self
    }

    fn reservations(&self) -> &dyn StockReservationRepository {
        self
    }

    fn synchronizations(&self) -> &dyn TransactionSynchronizations {
        self
    }
}

/// Copie: simulano il confine di persistenza.
fn copy_item(item: &StockItem) -> StockItem {
    StockItem::rehydrate(
        item.sku().to_owned(),
        item.product_name().to_owned(),
        item.on_hand(),
        item.allocated(),
        item.created_at(),
        item.updated_at(),
    )
}

fn copy_reservation(reservation: &StockReservation) -> StockReservation {
    StockReservation::rehydrate(
        reservation.id(),
        reservation.sku().to_owned(),
        reservation.customer_code().to_owned(),
        reservation.quantity(),
        reservation.note().map(str::to_owned),
        reservation.created_at(),
        reservation.updated_at(),
    )
}

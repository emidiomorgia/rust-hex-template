use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::event::{ReservationCancelled, ReservationPlaced, ReservationQuantityChanged};
use super::{ReservationPolicy, require_positive};
use crate::domain::exception::DomainError;
use crate::domain::shared::{AggregateRoot, PendingEvents};

/// Aggregato: prenotazione di una quantita' di uno SKU da parte di un cliente.
///
/// Lo stato cambia solo con operazioni di dominio, che verificano le regole e registrano i domain event. SKU e
/// cliente non cambiano dopo la creazione. Non conosce `StockItem`: la giacenza si aggiorna in reazione agli
/// eventi.
#[derive(Debug)]
pub struct StockReservation {
    id: Uuid,
    sku: String,
    customer_code: String,
    quantity: i32,
    note: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    events: PendingEvents,
}

impl StockReservation {
    /// Nuova prenotazione. L'id nasce nel dominio, quindi e' disponibile negli eventi prima del salvataggio.
    pub fn place(
        id: Uuid,
        sku: String,
        customer_code: String,
        quantity: i32,
        note: Option<String>,
        policy: &ReservationPolicy<'_>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        require_positive(quantity)?;
        policy.ensure_can_reserve(id, &sku, &customer_code, quantity)?;
        let mut reservation = Self::rehydrate(id, sku, customer_code, quantity, note, now, now);
        reservation.events.register(ReservationPlaced {
            reservation_id: id,
            sku: reservation.sku.clone(),
            customer_code: reservation.customer_code.clone(),
            quantity,
            occurred_at: now,
        });
        Ok(reservation)
    }

    /// Ricostruisce l'aggregato dallo store: nessuna regola e nessun evento.
    pub fn rehydrate(
        id: Uuid,
        sku: String,
        customer_code: String,
        quantity: i32,
        note: Option<String>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            sku,
            customer_code,
            quantity,
            note,
            created_at,
            updated_at,
            events: PendingEvents::default(),
        }
    }

    pub fn change(
        &mut self,
        new_quantity: i32,
        new_note: Option<String>,
        policy: &ReservationPolicy<'_>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        require_positive(new_quantity)?;
        // Una riduzione e' sempre ammessa, anche se nel frattempo la giacenza (e quindi il limite) e' calata
        if new_quantity > self.quantity {
            policy.ensure_can_reserve(self.id, &self.sku, &self.customer_code, new_quantity)?;
        }
        if new_quantity != self.quantity {
            self.events.register(ReservationQuantityChanged {
                reservation_id: self.id,
                sku: self.sku.clone(),
                customer_code: self.customer_code.clone(),
                previous_quantity: self.quantity,
                new_quantity,
                occurred_at: now,
            });
        }
        self.quantity = new_quantity;
        self.note = new_note;
        self.updated_at = now;
        Ok(())
    }

    pub fn cancel(&mut self, now: DateTime<Utc>) {
        self.events.register(ReservationCancelled {
            reservation_id: self.id,
            sku: self.sku.clone(),
            customer_code: self.customer_code.clone(),
            quantity: self.quantity,
            occurred_at: now,
        });
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn sku(&self) -> &str {
        &self.sku
    }

    pub fn customer_code(&self) -> &str {
        &self.customer_code
    }

    pub fn quantity(&self) -> i32 {
        self.quantity
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

/// Identita' basata sull'id.
impl PartialEq for StockReservation {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl AggregateRoot for StockReservation {
    fn pending_events(&mut self) -> &mut PendingEvents {
        &mut self.events
    }
}

/// Aggregato `StockReservation` e domain service `ReservationPolicy` (quota 50%).
#[cfg(test)]
mod tests {
    use std::any::Any;

    use super::*;
    use crate::application::testing::reservation::InMemoryReservationStore;
    use crate::domain::reservation::{StockItem, StockItemRepository, StockReservationRepository};

    const SKU: &str = "SKU-1";

    fn now() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    struct Fixture {
        store: InMemoryReservationStore,
    }

    impl Fixture {
        fn new() -> Self {
            let store = InMemoryReservationStore::default();
            let mut item = StockItem::register(SKU.into(), "Mouse".into(), 101, now()).unwrap();
            StockItemRepository::save(&store, &mut item).unwrap();
            Self { store }
        }

        fn policy(&self) -> ReservationPolicy<'_> {
            self.policy_with("0.5").unwrap()
        }

        fn policy_with(&self, share: &str) -> Result<ReservationPolicy<'_>, DomainError> {
            ReservationPolicy::new(&self.store, &self.store, share.parse().unwrap())
        }

        fn place(&self, customer: &str, quantity: i32) -> Result<StockReservation, DomainError> {
            let mut reservation = StockReservation::place(
                Uuid::new_v4(),
                SKU.into(),
                customer.into(),
                quantity,
                None,
                &self.policy(),
                now(),
            )?;
            StockReservationRepository::save(&self.store, &mut reservation)?;
            Ok(reservation)
        }
    }

    /// Verifica che ci sia un solo evento, uguale a quello atteso.
    fn assert_only_event<E: DomainEvent + PartialEq>(
        reservation: &mut StockReservation,
        expected: &E,
    ) {
        let events = reservation.pull_domain_events();
        assert_eq!(events.len(), 1);
        let event: &dyn Any = &*events[0];
        assert_eq!(event.downcast_ref::<E>(), Some(expected));
    }

    use crate::domain::shared::DomainEvent;

    #[test]
    fn place_registers_the_event_once() {
        let fixture = Fixture::new();
        let id = Uuid::new_v4();
        let mut reservation = StockReservation::place(
            id,
            SKU.into(),
            "C1".into(),
            5,
            Some("nota".into()),
            &fixture.policy(),
            now(),
        )
        .unwrap();
        let expected = ReservationPlaced {
            reservation_id: id,
            sku: SKU.into(),
            customer_code: "C1".into(),
            quantity: 5,
            occurred_at: now(),
        };
        assert_only_event(&mut reservation, &expected);
        assert!(reservation.pull_domain_events().is_empty());
    }

    #[test]
    fn customer_share_counts_the_other_reservations_of_the_same_customer() {
        let fixture = Fixture::new();
        fixture.place("C1", 30).unwrap();
        fixture.place("C1", 20).unwrap(); // 50 = floor(101 * 0.5)
        assert!(matches!(
            fixture.place("C1", 1),
            Err(DomainError::CustomerShareExceeded { .. })
        ));
        fixture.place("C2", 50).unwrap();
    }

    #[test]
    fn unknown_sku_is_rejected() {
        let fixture = Fixture::new();
        let result = StockReservation::place(
            Uuid::new_v4(),
            "NOPE".into(),
            "C1".into(),
            1,
            None,
            &fixture.policy(),
            now(),
        );
        assert!(matches!(result, Err(DomainError::StockItemNotFound(_))));
    }

    #[test]
    fn increase_is_checked_without_counting_itself_twice() {
        let fixture = Fixture::new();
        let mut reservation = fixture.place("C1", 30).unwrap();
        reservation
            .change(50, None, &fixture.policy(), now())
            .unwrap();
        let expected = ReservationQuantityChanged {
            reservation_id: reservation.id(),
            sku: SKU.into(),
            customer_code: "C1".into(),
            previous_quantity: 30,
            new_quantity: 50,
            occurred_at: now(),
        };
        assert_only_event(&mut reservation, &expected);
        assert!(matches!(
            reservation.change(51, None, &fixture.policy(), now()),
            Err(DomainError::CustomerShareExceeded { .. })
        ));
        assert_eq!(reservation.quantity(), 50);
    }

    #[test]
    fn reduction_is_allowed_even_over_the_limit() {
        let fixture = Fixture::new();
        let mut reservation = fixture.place("C1", 50).unwrap();
        let mut item = StockItem::rehydrate(SKU.into(), "Mouse".into(), 50, 50, now(), now());
        StockItemRepository::save(&fixture.store, &mut item).unwrap(); // limite ora 25
        reservation
            .change(40, None, &fixture.policy(), now())
            .unwrap();
    }

    #[test]
    fn changing_only_the_note_raises_no_event() {
        let fixture = Fixture::new();
        let mut reservation = fixture.place("C1", 5).unwrap();
        reservation
            .change(5, Some("nuova".into()), &fixture.policy(), now())
            .unwrap();
        assert_eq!(reservation.note(), Some("nuova"));
        assert!(reservation.pull_domain_events().is_empty());
    }

    #[test]
    fn cancel_registers_the_quantity_to_release() {
        let fixture = Fixture::new();
        let mut reservation = fixture.place("C1", 5).unwrap();
        reservation.cancel(now());
        let expected = ReservationCancelled {
            reservation_id: reservation.id(),
            sku: SKU.into(),
            customer_code: "C1".into(),
            quantity: 5,
            occurred_at: now(),
        };
        assert_only_event(&mut reservation, &expected);
    }

    #[test]
    fn share_must_be_between_zero_and_one() {
        let fixture = Fixture::new();
        for share in ["0", "1.1"] {
            let result = fixture.policy_with(share).map(drop);
            assert!(matches!(result, Err(DomainError::InvalidArgument(_))));
        }
    }
}

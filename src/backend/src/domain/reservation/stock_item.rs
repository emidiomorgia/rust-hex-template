use chrono::{DateTime, Utc};

use super::require_positive;
use crate::domain::exception::DomainError;
use crate::domain::shared::{AggregateRoot, PendingEvents};

/// Aggregato: giacenza di uno SKU. Invariante: `0 <= allocated <= on_hand`.
#[derive(Debug)]
pub struct StockItem {
    sku: String,
    product_name: String,
    on_hand: i32,
    allocated: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    events: PendingEvents,
}

impl StockItem {
    pub fn register(
        sku: String,
        product_name: String,
        on_hand: i32,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        require_not_negative(on_hand)?;
        Ok(Self::rehydrate(sku, product_name, on_hand, 0, now, now))
    }

    /// Ricostruisce l'aggregato dallo store: nessuna regola e nessun evento.
    pub fn rehydrate(
        sku: String,
        product_name: String,
        on_hand: i32,
        allocated: i32,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            sku,
            product_name,
            on_hand,
            allocated,
            created_at,
            updated_at,
            events: PendingEvents::default(),
        }
    }

    pub fn available(&self) -> i32 {
        self.on_hand - self.allocated
    }

    /// Impegna merce per una prenotazione.
    pub fn allocate(&mut self, quantity: i32, now: DateTime<Utc>) -> Result<(), DomainError> {
        require_positive(quantity)?;
        if quantity > self.available() {
            return Err(DomainError::InsufficientStock {
                sku: self.sku.clone(),
                requested: quantity,
                available: self.available(),
            });
        }
        self.allocated += quantity;
        self.updated_at = now;
        Ok(())
    }

    /// Libera merce impegnata in precedenza.
    pub fn release(&mut self, quantity: i32, now: DateTime<Utc>) -> Result<(), DomainError> {
        require_positive(quantity)?;
        if quantity > self.allocated {
            return Err(DomainError::IllegalState(format!(
                "Cannot release {quantity} units of '{}': only {} allocated",
                self.sku, self.allocated
            )));
        }
        self.allocated -= quantity;
        self.updated_at = now;
        Ok(())
    }

    /// Rettifica della giacenza fisica (inventario, carico, scarico).
    pub fn adjust_on_hand(
        &mut self,
        new_on_hand: i32,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        require_not_negative(new_on_hand)?;
        if new_on_hand < self.allocated {
            return Err(DomainError::StockBelowAllocated {
                sku: self.sku.clone(),
                on_hand: new_on_hand,
                allocated: self.allocated,
            });
        }
        self.on_hand = new_on_hand;
        self.updated_at = now;
        Ok(())
    }

    pub fn sku(&self) -> &str {
        &self.sku
    }

    pub fn product_name(&self) -> &str {
        &self.product_name
    }

    pub fn on_hand(&self) -> i32 {
        self.on_hand
    }

    pub fn allocated(&self) -> i32 {
        self.allocated
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

fn require_not_negative(on_hand: i32) -> Result<(), DomainError> {
    if on_hand >= 0 {
        Ok(())
    } else {
        Err(DomainError::InvalidArgument("onHand must be >= 0".into()))
    }
}

/// Identita' basata sullo SKU.
impl PartialEq for StockItem {
    fn eq(&self, other: &Self) -> bool {
        self.sku == other.sku
    }
}

impl AggregateRoot for StockItem {
    fn pending_events(&mut self) -> &mut PendingEvents {
        &mut self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn t1() -> DateTime<Utc> {
        "2026-01-02T10:00:00Z".parse().unwrap()
    }

    fn item() -> StockItem {
        StockItem::register("SKU-1".into(), "Mouse".into(), 10, t0()).unwrap()
    }

    #[test]
    fn allocate_and_release_move_the_available_quantity() {
        let mut item = item();
        item.allocate(10, t1()).unwrap();
        assert_eq!(item.available(), 0);
        assert_eq!(item.updated_at(), t1());
        item.release(4, t1()).unwrap();
        assert_eq!(item.allocated(), 6);
        assert_eq!(item.available(), 4);
    }

    #[test]
    fn cannot_allocate_more_than_available() {
        let mut item = item();
        item.allocate(8, t1()).unwrap();
        let result = item.allocate(3, t1());
        assert!(matches!(result, Err(DomainError::InsufficientStock { .. })));
        assert_eq!(item.allocated(), 8);
    }

    #[test]
    fn cannot_release_more_than_allocated() {
        let mut item = item();
        item.allocate(2, t1()).unwrap();
        let result = item.release(3, t1());
        assert!(matches!(result, Err(DomainError::IllegalState(_))));
    }

    #[test]
    fn on_hand_cannot_go_below_allocated() {
        let mut item = item();
        item.allocate(5, t1()).unwrap();
        let result = item.adjust_on_hand(4, t1());
        assert!(matches!(
            result,
            Err(DomainError::StockBelowAllocated { .. })
        ));
        item.adjust_on_hand(5, t1()).unwrap();
        assert_eq!(item.available(), 0);
    }

    #[test]
    fn rejects_non_positive_quantities() {
        let mut item = item();
        for result in [
            item.allocate(0, t1()),
            item.release(-1, t1()),
            item.adjust_on_hand(-1, t1()),
        ] {
            assert!(matches!(result, Err(DomainError::InvalidArgument(_))));
        }
    }
}

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::shared::DomainEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationPlaced {
    pub reservation_id: Uuid,
    pub sku: String,
    pub customer_code: String,
    pub quantity: i32,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationQuantityChanged {
    pub reservation_id: Uuid,
    pub sku: String,
    pub customer_code: String,
    pub previous_quantity: i32,
    pub new_quantity: i32,
    pub occurred_at: DateTime<Utc>,
}

impl ReservationQuantityChanged {
    pub fn delta(&self) -> i32 {
        self.new_quantity - self.previous_quantity
    }
}

/// `quantity` e' la quantita' liberata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationCancelled {
    pub reservation_id: Uuid,
    pub sku: String,
    pub customer_code: String,
    pub quantity: i32,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for ReservationPlaced {
    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}

impl DomainEvent for ReservationQuantityChanged {
    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}

impl DomainEvent for ReservationCancelled {
    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}

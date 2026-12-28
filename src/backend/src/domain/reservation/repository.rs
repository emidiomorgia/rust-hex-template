use uuid::Uuid;

use super::{StockItem, StockReservation};
use crate::domain::exception::DomainError;

/// Repository dell'aggregato `StockItem`. Fa parte del dominio perche' lo usa `ReservationPolicy`.
pub trait StockItemRepository: Send + Sync {
    fn find_by_sku(&self, sku: &str) -> Result<Option<StockItem>, DomainError>;
    /// Inserisce o aggiorna l'aggregato e affida al bus i suoi domain event.
    fn save(&self, stock_item: &mut StockItem) -> Result<(), DomainError>;
}

/// Repository dell'aggregato `StockReservation`.
pub trait StockReservationRepository: Send + Sync {
    fn find_by_id(&self, id: Uuid) -> Result<Option<StockReservation>, DomainError>;
    /// Quantita' totale prenotata dal cliente sullo SKU, esclusa la prenotazione indicata.
    /// Attraversa piu' istanze dell'aggregato: si puo' calcolare solo sullo store.
    fn sum_reserved_quantity(
        &self,
        sku: &str,
        customer_code: &str,
        excluded_reservation_id: Uuid,
    ) -> Result<i64, DomainError>;
    /// Inserisce o aggiorna l'aggregato e affida al bus i suoi domain event.
    fn save(&self, reservation: &mut StockReservation) -> Result<(), DomainError>;
    /// Rimuove l'aggregato e affida al bus i suoi domain event.
    fn delete(&self, reservation: &mut StockReservation) -> Result<(), DomainError>;
}

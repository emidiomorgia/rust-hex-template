use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::cqs::UnitOfWork;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::outbound::TransactionSynchronizations;
use crate::application::reservation::view::{ReservationView, StockItemView};
use crate::domain::exception::DomainError;
use crate::domain::reservation::{StockItemRepository, StockReservationRepository};

/// Transazione di un command sulle prenotazioni: da' agli handler i repository che vi partecipano.
pub trait ReservationUnitOfWork: UnitOfWork {
    fn stock_items(&self) -> &dyn StockItemRepository;
    fn reservations(&self) -> &dyn StockReservationRepository;
    fn synchronizations(&self) -> &dyn TransactionSynchronizations;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationIntegrationEventType {
    Confirmed,
    Changed,
    Cancelled,
}

/// Esito di un'operazione sulle prenotazioni, destinato agli altri microservizi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationIntegrationEvent {
    pub event_type: ReservationIntegrationEventType,
    pub reservation_id: Uuid,
    pub sku: String,
    pub customer_code: String,
    pub quantity: i32,
    /// Quantita' ancora disponibile dopo l'operazione.
    pub available: i32,
    pub occurred_at: DateTime<Utc>,
}

pub trait ReservationIntegrationEventPublisher: Send + Sync {
    /// Invia l'evento dopo il commit della transazione. Senza transazione (`None`) lo rifiuta: non ci sarebbe un
    /// esito da comunicare.
    fn publish(
        &self,
        event: ReservationIntegrationEvent,
        transaction: Option<&dyn TransactionSynchronizations>,
    ) -> Result<(), DomainError>;
}

/// Lato lettura: restituisce view, non aggregati.
pub trait ReservationReadRepository: Send + Sync {
    fn find_reservation(&self, id: Uuid) -> Result<Option<ReservationView>, DomainError>;
    fn search_reservations(
        &self,
        sku: Option<&str>,
        customer_code: Option<&str>,
        page: &PageRequest,
    ) -> Result<PageResult<ReservationView>, DomainError>;
    fn find_stock_item(&self, sku: &str) -> Result<Option<StockItemView>, DomainError>;
    fn search_stock_items(
        &self,
        sku: Option<&str>,
        page: &PageRequest,
    ) -> Result<PageResult<StockItemView>, DomainError>;
}

use std::sync::Arc;

use crate::application::cqs::DomainEventHandler;
use crate::application::reservation::port::{
    ReservationIntegrationEvent, ReservationIntegrationEventPublisher,
    ReservationIntegrationEventType, ReservationUnitOfWork,
};
use crate::domain::exception::DomainError;
use crate::domain::reservation::StockItem;
use crate::domain::reservation::event::{
    ReservationCancelled, ReservationPlaced, ReservationQuantityChanged,
};

type Transaction = dyn ReservationUnitOfWork;

/// Application service, lato domain event: quando una prenotazione cambia aggiorna il secondo aggregato
/// (`StockItem`) e prepara l'integration event.
///
/// Gira nella stessa transazione del command che ha salvato la prenotazione: se la merce non basta, l'errore
/// annulla anche la prenotazione e non parte nessun messaggio.
pub struct ReservationDomainEventHandler {
    integration_events: Arc<dyn ReservationIntegrationEventPublisher>,
}

impl ReservationDomainEventHandler {
    pub fn new(integration_events: Arc<dyn ReservationIntegrationEventPublisher>) -> Self {
        Self { integration_events }
    }

    /// Modifica lo `StockItem` dello SKU e restituisce la quantita' disponibile dopo il salvataggio.
    fn update_stock(
        transaction: &Transaction,
        sku: &str,
        update: impl FnOnce(&mut StockItem) -> Result<(), DomainError>,
    ) -> Result<i32, DomainError> {
        let mut stock_item = transaction
            .stock_items()
            .find_by_sku(sku)?
            .ok_or_else(|| DomainError::StockItemNotFound(sku.to_owned()))?;
        update(&mut stock_item)?;
        transaction.stock_items().save(&mut stock_item)?;
        Ok(stock_item.available())
    }
}

impl DomainEventHandler<ReservationPlaced, Transaction> for ReservationDomainEventHandler {
    fn handle(
        &self,
        event: &ReservationPlaced,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let available = Self::update_stock(transaction, &event.sku, |item| {
            item.allocate(event.quantity, event.occurred_at)
        })?;
        self.integration_events.publish(
            ReservationIntegrationEvent {
                event_type: ReservationIntegrationEventType::Confirmed,
                reservation_id: event.reservation_id,
                sku: event.sku.clone(),
                customer_code: event.customer_code.clone(),
                quantity: event.quantity,
                available,
                occurred_at: event.occurred_at,
            },
            Some(transaction.synchronizations()),
        )
    }
}

impl DomainEventHandler<ReservationQuantityChanged, Transaction> for ReservationDomainEventHandler {
    fn handle(
        &self,
        event: &ReservationQuantityChanged,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let available = Self::update_stock(transaction, &event.sku, |item| {
            if event.delta() > 0 {
                item.allocate(event.delta(), event.occurred_at)
            } else {
                item.release(-event.delta(), event.occurred_at)
            }
        })?;
        self.integration_events.publish(
            ReservationIntegrationEvent {
                event_type: ReservationIntegrationEventType::Changed,
                reservation_id: event.reservation_id,
                sku: event.sku.clone(),
                customer_code: event.customer_code.clone(),
                quantity: event.new_quantity,
                available,
                occurred_at: event.occurred_at,
            },
            Some(transaction.synchronizations()),
        )
    }
}

impl DomainEventHandler<ReservationCancelled, Transaction> for ReservationDomainEventHandler {
    fn handle(
        &self,
        event: &ReservationCancelled,
        transaction: &Transaction,
    ) -> Result<(), DomainError> {
        let available = Self::update_stock(transaction, &event.sku, |item| {
            item.release(event.quantity, event.occurred_at)
        })?;
        self.integration_events.publish(
            ReservationIntegrationEvent {
                event_type: ReservationIntegrationEventType::Cancelled,
                reservation_id: event.reservation_id,
                sku: event.sku.clone(),
                customer_code: event.customer_code.clone(),
                quantity: event.quantity,
                available,
                occurred_at: event.occurred_at,
            },
            Some(transaction.synchronizations()),
        )
    }
}

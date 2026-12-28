use std::sync::Arc;

use serde::Serialize;
use uuid::Uuid;

use super::emitter::{Emitter, IntegrationEventMessage, send_after_commit};
use crate::application::port::outbound::TransactionSynchronizations;
use crate::application::reservation::port::{
    ReservationIntegrationEvent, ReservationIntegrationEventPublisher,
    ReservationIntegrationEventType,
};
use crate::domain::exception::DomainError;

pub const STOCK_RESERVATION_TOPIC: &str = "catalog.stock-reservation.v1";

/// Contratto dell'integration event in uscita (chiave = id prenotazione). `eventType`:
/// StockReservationConfirmed, StockReservationChanged, StockReservationCancelled.
pub type StockReservationMessage = IntegrationEventMessage<StockReservationData>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockReservationData {
    pub reservation_id: Uuid,
    pub sku: String,
    pub customer_code: String,
    pub quantity: i32,
    pub available: i32,
}

/// Invia l'integration event solo dopo il commit della transazione che ha aggiornato i due aggregati. Senza
/// transazione rifiuta l'evento: non ci sarebbe un esito da comunicare.
///
/// Limite noto (niente outbox): se il broker non e' raggiungibile dopo il commit l'evento si perde e resta solo
/// il log dell'errore.
pub struct KafkaReservationIntegrationEventPublisher {
    emitter: Arc<dyn Emitter<StockReservationData>>,
}

impl KafkaReservationIntegrationEventPublisher {
    pub fn new(emitter: Arc<dyn Emitter<StockReservationData>>) -> Self {
        Self { emitter }
    }
}

impl ReservationIntegrationEventPublisher for KafkaReservationIntegrationEventPublisher {
    fn publish(
        &self,
        event: ReservationIntegrationEvent,
        transaction: Option<&dyn TransactionSynchronizations>,
    ) -> Result<(), DomainError> {
        let transaction = transaction.ok_or_else(|| {
            DomainError::IllegalState("Integration events require an active transaction".into())
        })?;
        // Chiave = id prenotazione: gli eventi della stessa prenotazione restano ordinati nella stessa partizione
        let key = event.reservation_id.to_string();
        send_after_commit(&self.emitter, key, to_message(event), transaction);
        Ok(())
    }
}

fn to_message(event: ReservationIntegrationEvent) -> StockReservationMessage {
    IntegrationEventMessage {
        event_id: Uuid::new_v4(),
        event_type: match event.event_type {
            ReservationIntegrationEventType::Confirmed => "StockReservationConfirmed",
            ReservationIntegrationEventType::Changed => "StockReservationChanged",
            ReservationIntegrationEventType::Cancelled => "StockReservationCancelled",
        },
        occurred_at: event.occurred_at,
        data: StockReservationData {
            reservation_id: event.reservation_id,
            sku: event.sku,
            customer_code: event.customer_code,
            quantity: event.quantity,
            available: event.available,
        },
    }
}

/// Porting di `KafkaReservationIntegrationEventPublisherUnitTest`.
#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::{DateTime, Utc};

    use super::super::emitter::MockEmitter;
    use super::*;
    use crate::application::port::outbound::{TransactionCallback, TransactionOutcome};

    /// Al posto di `TransactionSynchronizationRegistry`.
    #[derive(Default)]
    struct Registry(Mutex<Vec<TransactionCallback>>);

    impl TransactionSynchronizations for Registry {
        fn register(&self, callback: TransactionCallback) {
            self.0.lock().unwrap().push(callback);
        }
    }

    fn now() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn event(event_type: ReservationIntegrationEventType, id: Uuid) -> ReservationIntegrationEvent {
        ReservationIntegrationEvent {
            event_type,
            reservation_id: id,
            sku: "SKU-1".into(),
            customer_code: "C1".into(),
            quantity: 5,
            available: 95,
            occurred_at: now(),
        }
    }

    /// Pubblica in una transazione e restituisce l'unica azione registrata.
    fn publish_in_transaction(
        emitter: MockEmitter<StockReservationData>,
        event: ReservationIntegrationEvent,
    ) -> TransactionCallback {
        let transaction = Registry::default();
        KafkaReservationIntegrationEventPublisher::new(Arc::new(emitter))
            .publish(event, Some(&transaction))
            .unwrap();
        let mut callbacks = transaction.0.into_inner().unwrap();
        assert_eq!(callbacks.len(), 1);
        callbacks.remove(0)
    }

    #[test]
    fn sends_only_after_commit_keyed_by_reservation_id() {
        let id = Uuid::new_v4();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let recorded = sent.clone();
        let mut emitter = MockEmitter::new();
        emitter
            .expect_send()
            .returning(move |key, message| recorded.lock().unwrap().push((key, message)));

        let after_completion = publish_in_transaction(
            emitter,
            event(ReservationIntegrationEventType::Confirmed, id),
        );
        assert!(sent.lock().unwrap().is_empty());

        after_completion(TransactionOutcome::Committed);

        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        let (key, message) = &sent[0];
        assert_eq!(message.event_type, "StockReservationConfirmed");
        assert_eq!(message.occurred_at, now());
        assert_eq!(
            message.data,
            StockReservationData {
                reservation_id: id,
                sku: "SKU-1".into(),
                customer_code: "C1".into(),
                quantity: 5,
                available: 95,
            }
        );
        assert_eq!(*key, id.to_string());
    }

    #[test]
    fn does_not_send_on_rollback() {
        // Nessuna aspettativa: un invio farebbe fallire il test
        let after_completion = publish_in_transaction(
            MockEmitter::new(),
            event(ReservationIntegrationEventType::Cancelled, Uuid::new_v4()),
        );

        after_completion(TransactionOutcome::RolledBack);
    }

    #[test]
    fn requires_a_transaction() {
        let publisher =
            KafkaReservationIntegrationEventPublisher::new(Arc::new(MockEmitter::new()));

        let result = publisher.publish(
            event(ReservationIntegrationEventType::Changed, Uuid::new_v4()),
            None,
        );

        assert!(matches!(result, Err(DomainError::IllegalState(_))));
    }
}

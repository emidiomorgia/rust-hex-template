//! Invio di integration event su un topic: equivalente di `Emitter` e `MutinyEmitter` di SmallRye.
//!
//! I publisher dipendono dai trait, cosi' i test li sostituiscono con un mock.

use std::fmt::Display;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::producer::{KafkaProducer, OutgoingRecord};
use crate::application::port::outbound::{TransactionOutcome, TransactionSynchronizations};
use crate::domain::exception::BoxError;

/// Busta comune a tutti gli integration event in uscita; `D` e' il contratto del singolo evento.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationEventMessage<D> {
    pub event_id: Uuid,
    pub event_type: &'static str,
    pub occurred_at: DateTime<Utc>,
    pub data: D,
}

/// Invio senza attesa: un fallimento finisce nel log, non al chiamante.
#[cfg_attr(test, mockall::automock)]
pub trait Emitter<D: Send + Sync + 'static>: Send + Sync {
    fn send(&self, key: String, message: IntegrationEventMessage<D>);
}

/// Invio che attende la conferma del broker. Nulla parte finche' la future non viene attesa.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ReactiveEmitter<D: Send + Sync + 'static>: Send + Sync {
    async fn send(&self, key: String, message: IntegrationEventMessage<D>) -> Result<(), BoxError>;
}

/// Emitter su un topic Kafka; vale per entrambi gli stack.
pub struct KafkaEmitter {
    producer: KafkaProducer,
    topic: &'static str,
}

impl KafkaEmitter {
    pub fn new(producer: KafkaProducer, topic: &'static str) -> Self {
        Self { producer, topic }
    }

    fn record<'a>(&'a self, key: &'a str, payload: &'a [u8]) -> OutgoingRecord<'a> {
        OutgoingRecord {
            topic: self.topic,
            key: Some(key.as_bytes()),
            payload: Some(payload),
            headers: None,
        }
    }
}

impl<D: Serialize + Send + Sync + 'static> Emitter<D> for KafkaEmitter {
    fn send(&self, key: String, message: IntegrationEventMessage<D>) {
        let (event_type, event_id) = (message.event_type, message.event_id);
        let payload = match serde_json::to_vec(&message) {
            Ok(payload) => payload,
            Err(error) => return log_lost_event(event_type, event_id, &key, &error),
        };
        let logged_key = key.clone();
        self.producer
            .send(self.record(&key, &payload), move |result| {
                if let Err(error) = result {
                    log_lost_event(event_type, event_id, &logged_key, &error);
                }
            });
    }
}

#[async_trait]
impl<D: Serialize + Send + Sync + 'static> ReactiveEmitter<D> for KafkaEmitter {
    async fn send(&self, key: String, message: IntegrationEventMessage<D>) -> Result<(), BoxError> {
        let payload = serde_json::to_vec(&message)?;
        self.producer
            .send_and_wait(self.record(&key, &payload))
            .await
    }
}

/// Registra l'invio come azione successiva al commit; con un rollback non parte nulla.
/// Il messaggio e' gia' costruito: dopo il commit i dati di origine potrebbero essere cambiati.
pub fn send_after_commit<D: Send + Sync + 'static>(
    emitter: &Arc<dyn Emitter<D>>,
    key: String,
    message: IntegrationEventMessage<D>,
    transaction: &dyn TransactionSynchronizations,
) {
    let emitter = emitter.clone();
    transaction.register(Box::new(move |outcome| {
        if outcome == TransactionOutcome::Committed {
            emitter.send(key, message);
        }
    }));
}

/// Senza outbox un invio fallito dopo il commit non si recupera: resta il log.
pub fn log_lost_event(event_type: &str, event_id: Uuid, key: &str, error: &dyn Display) {
    tracing::error!(event_type, %event_id, key, %error, "Invio fallito: evento perso");
}

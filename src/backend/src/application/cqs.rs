//! Contratti CQS: messaggi, handler, bus e transazione.
//!
//! In Java il messaggio trasporta la risposta, perche' un evento CDI non restituisce valori. Qui la risposta e'
//! il valore di ritorno dell'handler, con tipo dichiarato dal messaggio.

use std::any::{Any, type_name};
use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::exception::DomainError;
use crate::domain::shared::DomainEvent;

/// Richiesta di modifica dello stato. Restituisce al piu' un identificativo, mai dati di lettura (CQS).
pub trait Command: Send + 'static {
    type Response: Send + 'static;
}

/// Richiesta di lettura, senza effetti sullo stato.
pub trait Query: Send + 'static {
    type Response: Send + 'static;
}

/// Transazione di un command, condivisa dall'handler e da quelli dei domain event che ne derivano.
/// Rilasciata senza `commit`, e' annullata.
pub trait UnitOfWork: Send + Sync {
    /// Prossimo domain event degli aggregati salvati, da consegnare prima del commit.
    fn next_event(&self) -> Option<Box<dyn DomainEvent>>;
    fn commit(&self) -> Result<(), DomainError>;
}

/// Apre una unit of work per ogni command.
pub trait UnitOfWorkFactory<U: ?Sized>: Send + Sync {
    fn begin(&self) -> Result<Arc<U>, DomainError>;
}

/// Gestisce un command dentro la transazione aperta dal bus.
pub trait CommandHandler<C: Command, U: ?Sized>: Send + Sync {
    fn handle(&self, command: C, unit_of_work: &U) -> Result<C::Response, DomainError>;
}

/// Reagisce a un domain event nella stessa transazione del command che lo ha provocato.
pub trait DomainEventHandler<E: DomainEvent, U: ?Sized>: Send + Sync {
    fn handle(&self, event: &E, unit_of_work: &U) -> Result<(), DomainError>;
}

pub trait QueryHandler<Q: Query>: Send + Sync {
    fn handle(&self, query: Q) -> Result<Q::Response, DomainError>;
}

/// Messaggio o risposta senza tipo statico: serve a tenere i bus utilizzabili come trait object.
pub type AnyMessage = Box<dyn Any + Send>;

/// Invia un command al suo handler, in modo asincrono, dentro una transazione.
///
/// La future si completa dopo il commit di tutto cio' che il command ha provocato: le scritture dell'handler e
/// quelle degli handler dei domain event. Se uno qualsiasi fallisce la transazione viene annullata e la future
/// termina con l'errore originale.
#[async_trait]
pub trait CommandBus: Send + Sync {
    /// Da usare tramite `dispatch`, che conserva i tipi.
    async fn send(
        &self,
        name: &'static str,
        command: AnyMessage,
    ) -> Result<AnyMessage, DomainError>;
}

impl dyn CommandBus + '_ {
    pub async fn dispatch<C: Command>(&self, command: C) -> Result<C::Response, DomainError> {
        let name = type_name::<C>();
        downcast(name, self.send(name, Box::new(command)).await?)
    }
}

/// Invia una query al suo handler, in modo asincrono e senza transazione.
#[async_trait]
pub trait QueryBus: Send + Sync {
    /// Da usare tramite `dispatch`, che conserva i tipi.
    async fn send(&self, name: &'static str, query: AnyMessage) -> Result<AnyMessage, DomainError>;
}

impl dyn QueryBus + '_ {
    pub async fn dispatch<Q: Query>(&self, query: Q) -> Result<Q::Response, DomainError> {
        let name = type_name::<Q>();
        downcast(name, self.send(name, Box::new(query)).await?)
    }
}

/// Recupera il tipo concreto; un tipo diverso e' un errore di registrazione dell'handler.
pub fn downcast<T: 'static>(name: &str, message: AnyMessage) -> Result<T, DomainError> {
    message
        .downcast::<T>()
        .map(|value| *value)
        .map_err(|_| DomainError::IllegalState(format!("Unexpected message type for {name}")))
}

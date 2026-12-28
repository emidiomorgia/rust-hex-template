use std::any::Any;
use std::fmt::Debug;

use chrono::{DateTime, Utc};

/// Fatto accaduto nel dominio. Resta interno al microservizio: verso l'esterno escono integration event.
pub trait DomainEvent: Any + Debug + Send + Sync {
    fn occurred_at(&self) -> DateTime<Utc>;
}

/// Eventi accumulati da un aggregato, in attesa di essere prelevati da chi lo salva.
#[derive(Debug, Default)]
pub struct PendingEvents(Vec<Box<dyn DomainEvent>>);

impl PendingEvents {
    pub fn register(&mut self, event: impl DomainEvent) {
        self.0.push(Box::new(event));
    }
}

/// Radice di aggregato: accumula i domain event generati dai propri metodi.
pub trait AggregateRoot {
    fn pending_events(&mut self) -> &mut PendingEvents;

    /// Restituisce gli eventi accumulati e li rimuove: ogni evento viene pubblicato una sola volta.
    fn pull_domain_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.pending_events().0)
    }
}

use std::any::{TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;

use super::{deliver, duplicate_handler, no_handler};
use crate::application::cqs::{AnyMessage, Query, QueryBus, QueryHandler, downcast};
use crate::domain::exception::{BoxError, DomainError};

type ErasedQueryHandler = Arc<dyn Fn(AnyMessage) -> Result<AnyMessage, DomainError> + Send + Sync>;

/// Query bus in memoria. Nessuna transazione: le query non scrivono.
#[derive(Default)]
pub struct InMemoryQueryBus {
    handlers: HashMap<TypeId, ErasedQueryHandler>,
}

impl InMemoryQueryBus {
    /// Una query ha un solo handler: una seconda registrazione e' un errore.
    pub fn query<Q: Query>(mut self, handler: Arc<dyn QueryHandler<Q>>) -> Result<Self, BoxError> {
        let name = type_name::<Q>();
        let erased: ErasedQueryHandler = Arc::new(move |query| {
            let response = handler.handle(downcast::<Q>(name, query)?)?;
            Ok(Box::new(response))
        });
        match self.handlers.insert(TypeId::of::<Q>(), erased) {
            None => Ok(self),
            Some(_) => Err(duplicate_handler(name)),
        }
    }
}

#[async_trait]
impl QueryBus for InMemoryQueryBus {
    async fn send(&self, name: &'static str, query: AnyMessage) -> Result<AnyMessage, DomainError> {
        let handler = self
            .handlers
            .get(&(*query).type_id())
            .cloned()
            .ok_or_else(|| no_handler(name))?;
        deliver(name, move || handler(query)).await
    }
}

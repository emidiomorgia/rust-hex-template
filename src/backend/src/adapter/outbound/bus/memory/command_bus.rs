use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::task;

use super::{deliver, duplicate_handler, no_handler};
use crate::application::cqs::{
    AnyMessage, Command, CommandBus, CommandHandler, DomainEventHandler, UnitOfWork,
    UnitOfWorkFactory, downcast,
};
use crate::domain::exception::{BoxError, DomainError};
use crate::domain::shared::DomainEvent;

type ErasedCommandHandler<U> =
    Arc<dyn Fn(AnyMessage, &U) -> Result<AnyMessage, DomainError> + Send + Sync>;
type ErasedEventHandler<U> =
    Arc<dyn Fn(&dyn DomainEvent, &U) -> Result<(), DomainError> + Send + Sync>;

/// Command bus in memoria, con una sola transazione per command.
///
/// Command e domain event sono consegnati uno dopo l'altro, mai in parallelo, perche' condividono la connessione
/// della transazione. Nessun thread resta bloccato in attesa tra una consegna e la successiva.
pub struct InMemoryCommandBus<U: ?Sized> {
    registry: Arc<Registry<U>>,
}

struct Registry<U: ?Sized> {
    units_of_work: Arc<dyn UnitOfWorkFactory<U>>,
    commands: HashMap<TypeId, ErasedCommandHandler<U>>,
    events: HashMap<TypeId, Vec<(&'static str, ErasedEventHandler<U>)>>,
}

/// Registrazione degli handler, all'avvio.
pub struct CommandBusBuilder<U: ?Sized>(Registry<U>);

impl<U: ?Sized + UnitOfWork + 'static> InMemoryCommandBus<U> {
    pub fn builder(units_of_work: Arc<dyn UnitOfWorkFactory<U>>) -> CommandBusBuilder<U> {
        CommandBusBuilder(Registry {
            units_of_work,
            commands: HashMap::new(),
            events: HashMap::new(),
        })
    }
}

impl<U: ?Sized + UnitOfWork + 'static> CommandBusBuilder<U> {
    /// Un command ha un solo handler: una seconda registrazione e' un errore.
    pub fn command<C: Command>(
        mut self,
        handler: Arc<dyn CommandHandler<C, U>>,
    ) -> Result<Self, BoxError> {
        let name = type_name::<C>();
        let erased: ErasedCommandHandler<U> = Arc::new(move |command, unit_of_work| {
            let response = handler.handle(downcast::<C>(name, command)?, unit_of_work)?;
            Ok(Box::new(response))
        });
        match self.0.commands.insert(TypeId::of::<C>(), erased) {
            None => Ok(self),
            Some(_) => Err(duplicate_handler(name)),
        }
    }

    pub fn event<E: DomainEvent>(mut self, handler: Arc<dyn DomainEventHandler<E, U>>) -> Self {
        let name = type_name::<E>();
        let erased: ErasedEventHandler<U> = Arc::new(move |event, unit_of_work| {
            let event = (event as &dyn Any).downcast_ref::<E>().ok_or_else(|| {
                DomainError::IllegalState(format!("Unexpected message type for {name}"))
            })?;
            handler.handle(event, unit_of_work)
        });
        let handlers = self.0.events.entry(TypeId::of::<E>()).or_default();
        handlers.push((name, erased));
        self
    }

    pub fn build(self) -> InMemoryCommandBus<U> {
        InMemoryCommandBus {
            registry: Arc::new(self.0),
        }
    }
}

#[async_trait]
impl<U: ?Sized + UnitOfWork + 'static> CommandBus for InMemoryCommandBus<U> {
    /// Il lavoro prosegue in un task proprio: se il client si disconnette la transazione arriva comunque a
    /// commit o rollback, invece di restare a meta' tra due consegne.
    async fn send(
        &self,
        name: &'static str,
        command: AnyMessage,
    ) -> Result<AnyMessage, DomainError> {
        task::spawn(Arc::clone(&self.registry).run(name, command))
            .await
            .map_err(DomainError::infrastructure)?
    }
}

impl<U: ?Sized + UnitOfWork + 'static> Registry<U> {
    async fn run(
        self: Arc<Self>,
        name: &'static str,
        command: AnyMessage,
    ) -> Result<AnyMessage, DomainError> {
        let factory = Arc::clone(&self.units_of_work);
        let unit_of_work = deliver(name, move || factory.begin()).await?;
        let result = self.execute(name, command, &unit_of_work).await;
        // Senza commit e' qui che avviene il rollback: e' I/O bloccante, e la risposta lo attende
        deliver(name, move || {
            drop(unit_of_work);
            Ok(())
        })
        .await?;
        result
    }

    async fn execute(
        &self,
        name: &'static str,
        command: AnyMessage,
        unit_of_work: &Arc<U>,
    ) -> Result<AnyMessage, DomainError> {
        let handler = self
            .commands
            .get(&(*command).type_id())
            .cloned()
            .ok_or_else(|| no_handler(name))?;
        let transaction = Arc::clone(unit_of_work);
        let response = deliver(name, move || handler(command, &transaction)).await?;

        // Compresi gli eventi che gli handler aggiungono salvando altri aggregati
        while let Some(event) = unit_of_work.next_event() {
            self.deliver_event(event, unit_of_work).await?;
        }

        let transaction = Arc::clone(unit_of_work);
        deliver(name, move || transaction.commit()).await?;
        Ok(response)
    }

    async fn deliver_event(
        &self,
        event: Box<dyn DomainEvent>,
        unit_of_work: &Arc<U>,
    ) -> Result<(), DomainError> {
        let event: Arc<dyn DomainEvent> = event.into();
        let type_id = (&*event as &dyn Any).type_id();
        for (name, handler) in self.events.get(&type_id).into_iter().flatten() {
            let (handler, event) = (Arc::clone(handler), Arc::clone(&event));
            let transaction = Arc::clone(unit_of_work);
            deliver(name, move || handler(&*event, &transaction)).await?;
        }
        Ok(())
    }
}

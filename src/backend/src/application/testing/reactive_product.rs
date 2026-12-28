//! Fake reattivi dei prodotti, condivisi dai test del service e dell'handler di importazione.
//! Le operazioni sono lazy: nulla accade finche' la future non viene attesa.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::{self, BoxStream};

use super::product::InMemoryProductRepository;
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::reactive::{
    ReactiveProductEventPublisher, ReactiveProductRepository, ReactiveProductTransactions,
    ReactiveProductUnitOfWork,
};
use crate::application::port::outbound::{ProductRepository, ProductSearchCriteria};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

/// Registro condiviso di commit, rollback e pubblicazioni, nell'ordine in cui accadono.
#[derive(Clone, Default)]
pub struct EventLog(Arc<Mutex<Vec<String>>>);

impl EventLog {
    pub fn add(&self, event: impl Into<String>) {
        self.0.lock().unwrap().push(event.into());
    }

    pub fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }
}

/// Delega al fake dello stack bloccante. I cloni condividono gli stessi dati.
#[derive(Clone, Default)]
pub struct InMemoryReactiveProductRepository(InMemoryProductRepository);

impl InMemoryReactiveProductRepository {
    pub fn size(&self) -> usize {
        self.0.size()
    }
}

#[async_trait]
impl ReactiveProductRepository for InMemoryReactiveProductRepository {
    async fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError> {
        self.0.search(criteria, page)
    }

    fn stream(
        &self,
        criteria: ProductSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Product, DomainError>> {
        let delegate = self.0.clone();
        stream::once(async move {
            let found = PageRequest::new(0, i32::MAX, sort_by, direction)
                .and_then(|page| delegate.search(&criteria, &page));
            stream::iter(match found {
                Ok(page) => page.content.into_iter().map(Ok).collect(),
                Err(error) => vec![Err(error)],
            })
        })
        .flatten()
        .boxed()
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError> {
        self.0.find_by_id(id)
    }

    async fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError> {
        self.0.exists_by_sku(sku)
    }

    async fn save(&self, product: &Product) -> Result<Product, DomainError> {
        self.0.save(product)
    }

    async fn delete_by_id(&self, id: i64) -> Result<bool, DomainError> {
        self.0.delete_by_id(id)
    }
}

/// Transazioni finte: annotano nel registro `commit` o, se rilasciate prima, `rollback`.
pub struct RecordingReactiveTransactions {
    pub repository: InMemoryReactiveProductRepository,
    pub events: EventLog,
}

#[async_trait]
impl ReactiveProductTransactions for RecordingReactiveTransactions {
    async fn begin(&self) -> Result<Box<dyn ReactiveProductUnitOfWork>, DomainError> {
        Ok(Box::new(RecordingUnitOfWork {
            repository: self.repository.clone(),
            events: self.events.clone(),
            committed: false,
        }))
    }
}

struct RecordingUnitOfWork {
    repository: InMemoryReactiveProductRepository,
    events: EventLog,
    committed: bool,
}

#[async_trait]
impl ReactiveProductUnitOfWork for RecordingUnitOfWork {
    fn products(&self) -> &dyn ReactiveProductRepository {
        &self.repository
    }

    async fn commit(mut self: Box<Self>) -> Result<(), DomainError> {
        self.committed = true;
        self.events.add("commit");
        Ok(())
    }
}

impl Drop for RecordingUnitOfWork {
    fn drop(&mut self) {
        if !self.committed {
            self.events.add("rollback");
        }
    }
}

/// Registra i prodotti pubblicati e annota `publish:<sku>` nel registro condiviso.
#[derive(Default)]
pub struct RecordingReactiveProductEventPublisher {
    events: EventLog,
    created: Mutex<Vec<Product>>,
}

impl RecordingReactiveProductEventPublisher {
    pub fn new(events: EventLog) -> Self {
        Self {
            events,
            created: Mutex::default(),
        }
    }

    pub fn created(&self) -> Vec<Product> {
        self.created.lock().unwrap().clone()
    }
}

#[async_trait]
impl ReactiveProductEventPublisher for RecordingReactiveProductEventPublisher {
    async fn publish_created(&self, product: &Product) {
        self.created.lock().unwrap().push(product.clone());
        self.events.add(format!("publish:{}", product.sku));
    }
}

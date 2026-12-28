//! Fake in memoria delle port dei prodotti: repository, transazioni e publisher.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::{
    ProductEventPublisher, ProductRepository, ProductSearchCriteria, ProductTransactions,
    ProductUnitOfWork, TransactionCallback, TransactionOutcome, TransactionSynchronizations,
};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

#[derive(Default)]
struct Store {
    products: BTreeMap<i64, Product>,
    sequence: i64,
}

/// I cloni condividono gli stessi dati.
#[derive(Clone, Default)]
pub struct InMemoryProductRepository(Arc<Mutex<Store>>);

impl InMemoryProductRepository {
    pub fn size(&self) -> usize {
        self.0.lock().unwrap().products.len()
    }
}

impl ProductRepository for InMemoryProductRepository {
    fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError> {
        let name = criteria.name.as_ref().map(|n| n.to_lowercase());
        let category = criteria.category.as_ref().map(|c| c.to_lowercase());
        let mut all: Vec<Product> = self
            .0
            .lock()
            .unwrap()
            .products
            .values()
            .filter(|p| {
                name.as_ref()
                    .is_none_or(|n| p.name.to_lowercase().contains(n))
                    && category
                        .as_ref()
                        .is_none_or(|c| &p.category.to_lowercase() == c)
                    && criteria.min_price.as_ref().is_none_or(|m| &p.price >= m)
                    && criteria.max_price.as_ref().is_none_or(|m| &p.price <= m)
                    && criteria.active.is_none_or(|a| p.active == a)
            })
            .cloned()
            .collect();
        all.sort_by(|a, b| {
            let ordering: Ordering = match page.sort_by() {
                Some("price") => a.price.cmp(&b.price),
                Some("sku") => a.sku.cmp(&b.sku),
                Some("createdAt") => a.created_at.cmp(&b.created_at),
                Some("name") => a.name.cmp(&b.name),
                _ => a.id.cmp(&b.id),
            };
            match page.direction() {
                SortDirection::Asc => ordering,
                SortDirection::Desc => ordering.reverse(),
            }
        });
        let total = all.len() as i64;
        let content = all
            .into_iter()
            .skip(page.offset() as usize)
            .take(page.size() as usize)
            .collect();
        Ok(PageResult::new(content, total, page.page(), page.size()))
    }

    fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError> {
        Ok(self.0.lock().unwrap().products.get(&id).cloned())
    }

    fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .products
            .values()
            .any(|p| p.sku == sku))
    }

    fn save(&self, product: &Product) -> Result<Product, DomainError> {
        let mut store = self.0.lock().unwrap();
        let mut stored = product.clone();
        let id = match stored.id {
            Some(id) => id,
            None => {
                store.sequence += 1;
                store.sequence
            }
        };
        stored.id = Some(id);
        store.products.insert(id, stored.clone());
        Ok(stored)
    }

    fn delete_by_id(&self, id: i64) -> Result<bool, DomainError> {
        Ok(self.0.lock().unwrap().products.remove(&id).is_some())
    }
}

/// Transazioni finte: le scritture sono immediate (nessun rollback dei dati), le azioni registrate
/// ricevono l'esito.
pub struct InMemoryProductTransactions(pub InMemoryProductRepository);

impl ProductTransactions for InMemoryProductTransactions {
    fn begin(&self) -> Result<Box<dyn ProductUnitOfWork>, DomainError> {
        Ok(Box::new(InMemoryUnitOfWork {
            repository: self.0.clone(),
            synchronizations: RecordedCallbacks::default(),
        }))
    }
}

#[derive(Default)]
struct RecordedCallbacks(Mutex<Vec<TransactionCallback>>);

impl RecordedCallbacks {
    fn complete(&self, outcome: TransactionOutcome) {
        let callbacks = std::mem::take(&mut *self.0.lock().unwrap());
        for callback in callbacks {
            callback(outcome);
        }
    }
}

impl TransactionSynchronizations for RecordedCallbacks {
    fn register(&self, callback: TransactionCallback) {
        self.0.lock().unwrap().push(callback);
    }
}

struct InMemoryUnitOfWork {
    repository: InMemoryProductRepository,
    synchronizations: RecordedCallbacks,
}

impl ProductUnitOfWork for InMemoryUnitOfWork {
    fn products(&self) -> &dyn ProductRepository {
        &self.repository
    }

    fn synchronizations(&self) -> &dyn TransactionSynchronizations {
        &self.synchronizations
    }

    fn commit(self: Box<Self>) -> Result<(), DomainError> {
        self.synchronizations
            .complete(TransactionOutcome::Committed);
        Ok(())
    }
}

impl Drop for InMemoryUnitOfWork {
    fn drop(&mut self) {
        // Dopo il commit non resta nulla da eseguire
        self.synchronizations
            .complete(TransactionOutcome::RolledBack);
    }
}

/// Registra i prodotti pubblicati, senza Kafka.
#[derive(Default)]
pub struct RecordingProductEventPublisher(Mutex<Vec<Product>>);

impl RecordingProductEventPublisher {
    pub fn created(&self) -> Vec<Product> {
        self.0.lock().unwrap().clone()
    }
}

impl ProductEventPublisher for RecordingProductEventPublisher {
    fn publish_created(
        &self,
        product: &Product,
        _transaction: Option<&dyn TransactionSynchronizations>,
    ) {
        self.0.lock().unwrap().push(product.clone());
    }
}

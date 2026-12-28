//! Fake reattivo dei fornitori: delega a quello dello stack bloccante.
//! Le operazioni sono lazy: nulla accade finche' la future o lo stream non vengono consumati.

use std::sync::Arc;

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::{self, BoxStream};

use super::supplier::InMemorySupplierRepository;
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::reactive::ReactiveSupplierRepository;
use crate::application::port::outbound::{SupplierRepository, SupplierSearchCriteria};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

#[derive(Default)]
pub struct InMemoryReactiveSupplierRepository(Arc<InMemorySupplierRepository>);

impl InMemoryReactiveSupplierRepository {
    pub fn size(&self) -> usize {
        self.0.size()
    }
}

#[async_trait]
impl ReactiveSupplierRepository for InMemoryReactiveSupplierRepository {
    async fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError> {
        self.0.search(criteria, page)
    }

    fn stream(
        &self,
        criteria: SupplierSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Supplier, DomainError>> {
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

    async fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError> {
        self.0.find_by_id(id)
    }

    async fn exists_by_code(&self, code: &str) -> Result<bool, DomainError> {
        self.0.exists_by_code(code)
    }

    async fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError> {
        self.0.save(supplier)
    }

    async fn delete_by_id(&self, id: &str) -> Result<bool, DomainError> {
        self.0.delete_by_id(id)
    }
}

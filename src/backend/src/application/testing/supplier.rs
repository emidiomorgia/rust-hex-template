//! Fake in memoria della port di uscita dei fornitori: gli id sono stringhe opache ("s1", "s2"...).

use std::cmp::Ordering;
use std::sync::{Mutex, MutexGuard};

use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::{SupplierRepository, SupplierSearchCriteria};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

#[derive(Default)]
pub struct InMemorySupplierRepository {
    /// Elementi in ordine di inserimento e ultimo id assegnato.
    state: Mutex<(Vec<Supplier>, u64)>,
}

impl InMemorySupplierRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(&self) -> usize {
        self.state().0.len()
    }

    fn state(&self) -> MutexGuard<'_, (Vec<Supplier>, u64)> {
        self.state.lock().unwrap()
    }
}

fn sequence_of(supplier: &Supplier) -> Option<u64> {
    supplier.id.as_deref()?.get(1..)?.parse().ok()
}

fn compare(a: &Supplier, b: &Supplier, sort_by: Option<&str>) -> Ordering {
    match sort_by {
        Some("code") => a.code.cmp(&b.code),
        Some("createdAt") => a.created_at.cmp(&b.created_at),
        Some("name") => a.name.cmp(&b.name),
        _ => sequence_of(a).cmp(&sequence_of(b)),
    }
}

impl SupplierRepository for InMemorySupplierRepository {
    fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError> {
        let needle = criteria.name.as_ref().map(|name| name.to_lowercase());
        let mut all: Vec<Supplier> = self
            .state()
            .0
            .iter()
            .filter(|s| {
                needle
                    .as_ref()
                    .is_none_or(|n| s.name.to_lowercase().contains(n))
                    && criteria.country.as_ref().is_none_or(|c| s.country == *c)
                    && criteria
                        .category
                        .as_ref()
                        .is_none_or(|c| s.categories.contains(c))
                    && criteria.active.is_none_or(|a| s.active == a)
            })
            .cloned()
            .collect();
        all.sort_by(|a, b| {
            let ordering = compare(a, b, page.sort_by());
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

    fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError> {
        let state = self.state();
        Ok(state
            .0
            .iter()
            .find(|s| s.id.as_deref() == Some(id))
            .cloned())
    }

    fn exists_by_code(&self, code: &str) -> Result<bool, DomainError> {
        Ok(self.state().0.iter().any(|s| s.code == code))
    }

    fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError> {
        let mut state = self.state();
        let (items, sequence) = &mut *state;
        let mut stored = supplier.clone();
        if stored.id.is_none() {
            *sequence += 1;
            stored.id = Some(format!("s{sequence}"));
        }
        match items.iter_mut().find(|s| s.id == stored.id) {
            Some(existing) => *existing = stored.clone(),
            None => items.push(stored.clone()),
        }
        Ok(stored)
    }

    fn delete_by_id(&self, id: &str) -> Result<bool, DomainError> {
        let mut state = self.state();
        let before = state.0.len();
        state.0.retain(|s| s.id.as_deref() != Some(id));
        Ok(state.0.len() < before)
    }
}

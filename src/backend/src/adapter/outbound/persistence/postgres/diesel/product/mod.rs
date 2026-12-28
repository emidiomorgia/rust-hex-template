//! Adapter Diesel dei prodotti (`ProductPersistenceAdapter`) e relativa unit of work.

use std::sync::Arc;

use diesel::prelude::*;

use super::schema::product;
use super::{ConnectionSource, DieselTransaction, PgPool, db_error};
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::outbound::{
    ProductRepository, ProductSearchCriteria, ProductTransactions, ProductUnitOfWork,
    TransactionSynchronizations,
};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

mod queries;
mod row;
#[cfg(test)]
mod tests;

pub use queries::{SortColumn, name_pattern};
use row::{ProductRow, ProductValues};

pub struct DieselProductRepository {
    source: ConnectionSource,
}

impl DieselProductRepository {
    pub fn new(source: ConnectionSource) -> Self {
        Self { source }
    }
}

fn page_query<'a>(
    criteria: &ProductSearchCriteria,
    page: &PageRequest,
) -> queries::ProductQuery<'a> {
    queries::sorted(queries::filtered(criteria), page)
        .limit(i64::from(page.size()))
        .offset(page.offset())
}

fn to_page(rows: Vec<ProductRow>, total: i64, page: &PageRequest) -> PageResult<Product> {
    let content = rows.into_iter().map(Product::from).collect();
    PageResult::new(content, total, page.page(), page.size())
}

impl ProductRepository for DieselProductRepository {
    fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError> {
        self.source.with(|connection| {
            let rows = page_query(criteria, page)
                .load(connection)
                .map_err(db_error)?;
            let total = queries::filtered(criteria)
                .count()
                .get_result(connection)
                .map_err(db_error)?;
            Ok(to_page(rows, total, page))
        })
    }

    fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError> {
        self.source.with(|connection| {
            let row = product::table
                .find(id)
                .select(ProductRow::as_select())
                .first(connection)
                .optional()
                .map_err(db_error)?;
            Ok(row.map(Product::from))
        })
    }

    fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError> {
        self.source.with(|connection| {
            diesel::select(diesel::dsl::exists(
                product::table.filter(product::sku.eq(sku)),
            ))
            .get_result(connection)
            .map_err(db_error)
        })
    }

    fn save(&self, product: &Product) -> Result<Product, DomainError> {
        let values = ProductValues::from(product);
        self.source.with(|connection| {
            let row = match product.id {
                None => diesel::insert_into(product::table)
                    .values((&values, product::created_at.eq(product.created_at)))
                    .returning(ProductRow::as_returning())
                    .get_result(connection)
                    .map_err(db_error)?,
                Some(id) => diesel::update(product::table.find(id))
                    .set(&values)
                    .returning(ProductRow::as_returning())
                    .get_result(connection)
                    .optional()
                    .map_err(db_error)?
                    .ok_or(DomainError::ProductNotFound(id))?,
            };
            // La risposta riporta il prezzo ricevuto, con la sua scala, come l'entity gestita in Java
            Ok(Product {
                price: product.price.clone(),
                ..row.into()
            })
        })
    }

    fn delete_by_id(&self, id: i64) -> Result<bool, DomainError> {
        self.source.with(|connection| {
            let deleted = diesel::delete(product::table.find(id))
                .execute(connection)
                .map_err(db_error)?;
            Ok(deleted > 0)
        })
    }
}

/// Apre le transazioni delle scritture sui prodotti.
pub struct DieselProductTransactions {
    pool: PgPool,
}

impl DieselProductTransactions {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ProductTransactions for DieselProductTransactions {
    fn begin(&self) -> Result<Box<dyn ProductUnitOfWork>, DomainError> {
        let transaction = DieselTransaction::begin(&self.pool)?;
        let products =
            DieselProductRepository::new(ConnectionSource::Transaction(transaction.clone()));
        Ok(Box::new(DieselProductUnitOfWork {
            transaction,
            products,
        }))
    }
}

struct DieselProductUnitOfWork {
    transaction: Arc<DieselTransaction>,
    products: DieselProductRepository,
}

impl ProductUnitOfWork for DieselProductUnitOfWork {
    fn products(&self) -> &dyn ProductRepository {
        &self.products
    }

    fn synchronizations(&self) -> &dyn TransactionSynchronizations {
        self.transaction.as_ref()
    }

    fn commit(self: Box<Self>) -> Result<(), DomainError> {
        self.transaction.commit()
    }
}

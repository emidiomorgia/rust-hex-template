//! Casi d'uso dei prodotti, versione bloccante (`ProductApplicationService`).

use std::sync::Arc;

use crate::application::clock::Clock;
use crate::application::command::product::{
    CreateProductCommand, DeleteProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::application::mapper::product as mapper;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::inbound::ProductUseCase;
use crate::application::port::outbound::{
    ProductEventPublisher, ProductRepository, ProductSearchCriteria, ProductTransactions,
};
use crate::application::query::product::{GetProductByIdQuery, SearchProductsQuery};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

#[cfg(test)]
mod tests;

pub struct ProductApplicationService {
    /// Letture fuori transazione; le scritture usano il repository della unit of work.
    repository: Arc<dyn ProductRepository>,
    transactions: Arc<dyn ProductTransactions>,
    publisher: Arc<dyn ProductEventPublisher>,
    clock: Arc<dyn Clock>,
}

impl ProductApplicationService {
    pub fn new(
        repository: Arc<dyn ProductRepository>,
        transactions: Arc<dyn ProductTransactions>,
        publisher: Arc<dyn ProductEventPublisher>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            repository,
            transactions,
            publisher,
            clock,
        }
    }
}

impl ProductUseCase for ProductApplicationService {
    fn search(&self, query: SearchProductsQuery) -> Result<PageResult<ProductResult>, DomainError> {
        let criteria = ProductSearchCriteria {
            name: query.name,
            category: query.category,
            min_price: query.min_price,
            max_price: query.max_price,
            active: query.active,
        };
        let request = PageRequest::new(query.page, query.size, query.sort_by, query.direction)?;
        let page = self.repository.search(&criteria, &request)?;
        let content = page
            .content
            .into_iter()
            .map(mapper::to_result)
            .collect::<Result<_, _>>()?;
        Ok(PageResult::new(
            content,
            page.total_elements,
            page.page,
            page.size,
        ))
    }

    fn get_by_id(&self, query: GetProductByIdQuery) -> Result<ProductResult, DomainError> {
        mapper::to_result(load(self.repository.as_ref(), query.id)?)
    }

    fn create(&self, command: CreateProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin()?;
        let products = transaction.products();
        if products.exists_by_sku(&command.sku)? {
            return Err(DomainError::DuplicateSku(command.sku));
        }
        let saved = products.save(&mapper::to_new_product(command, self.clock.now()))?;
        self.publisher
            .publish_created(&saved, Some(transaction.synchronizations()));
        transaction.commit()?;
        mapper::to_result(saved)
    }

    fn replace(&self, command: ReplaceProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin()?;
        let products = transaction.products();
        let mut product = load(products, command.id)?;
        ensure_sku_available(products, &product, &command.sku)?;
        mapper::replace(command, self.clock.now(), &mut product);
        let saved = products.save(&product)?;
        transaction.commit()?;
        mapper::to_result(saved)
    }

    fn patch(&self, command: PatchProductCommand) -> Result<ProductResult, DomainError> {
        let transaction = self.transactions.begin()?;
        let products = transaction.products();
        let mut product = load(products, command.id)?;
        if let Some(sku) = &command.sku {
            ensure_sku_available(products, &product, sku)?;
        }
        mapper::patch(command, self.clock.now(), &mut product);
        let saved = products.save(&product)?;
        transaction.commit()?;
        mapper::to_result(saved)
    }

    fn delete(&self, command: DeleteProductCommand) -> Result<(), DomainError> {
        let transaction = self.transactions.begin()?;
        if !transaction.products().delete_by_id(command.id)? {
            return Err(DomainError::ProductNotFound(command.id));
        }
        transaction.commit()
    }
}

fn load(products: &dyn ProductRepository, id: i64) -> Result<Product, DomainError> {
    products
        .find_by_id(id)?
        .ok_or(DomainError::ProductNotFound(id))
}

fn ensure_sku_available(
    products: &dyn ProductRepository,
    current: &Product,
    requested: &str,
) -> Result<(), DomainError> {
    if current.sku != requested && products.exists_by_sku(requested)? {
        return Err(DomainError::DuplicateSku(requested.to_owned()));
    }
    Ok(())
}

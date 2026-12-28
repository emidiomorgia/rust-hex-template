//! Adapter SQLx dei prodotti (`ReactiveProductPersistenceAdapter`) e relativa unit of work. Stessa
//! tabella, stessa whitelist di ordinamento e stesso pattern sul nome dello stack bloccante.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use async_trait::async_trait;
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use futures::stream::{self, BoxStream};
use futures::{StreamExt, TryStreamExt};
use sqlx::pool::PoolConnection;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, Transaction};
use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard};

use crate::adapter::outbound::persistence::postgres::diesel::product::{SortColumn, name_pattern};
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::ProductSearchCriteria;
use crate::application::port::outbound::reactive::{
    ReactiveProductRepository, ReactiveProductTransactions, ReactiveProductUnitOfWork,
};
use crate::domain::exception::DomainError;
use crate::domain::model::Product;

const SELECT: &str = "SELECT id, sku, name, description, category, price, stock, active, \
                      created_at, updated_at FROM product";
const RETURNING: &str = " RETURNING id, sku, name, description, category, price, stock, active, \
                         created_at, updated_at";
/// Scala della colonna `price`.
const PRICE_SCALE: i64 = 2;

#[derive(Debug, Clone, sqlx::FromRow)]
struct ProductRow {
    id: i64,
    sku: String,
    name: String,
    description: Option<String>,
    category: String,
    price: BigDecimal,
    stock: i32,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ProductRow> for Product {
    fn from(row: ProductRow) -> Self {
        Self {
            id: Some(row.id),
            sku: row.sku,
            name: row.name,
            description: row.description,
            category: row.category,
            // SQLx non conserva la scala di NUMERIC: senza, 19.90 diventerebbe 19.9000
            price: row.price.with_scale(PRICE_SCALE),
            stock: row.stock,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Valore di un filtro o della paginazione, da passare come parametro.
#[derive(Debug, Clone, PartialEq)]
enum Param {
    Text(String),
    Decimal(BigDecimal),
    Bool(bool),
    Int(i64),
}

fn bind(query: &mut QueryBuilder<Postgres>, param: Param) {
    match param {
        Param::Text(value) => query.push_bind(value),
        Param::Decimal(value) => query.push_bind(value),
        Param::Bool(value) => query.push_bind(value),
        Param::Int(value) => query.push_bind(value),
    };
}

/// Condizioni in AND, ognuna con il valore che segue l'operatore.
fn conditions(criteria: &ProductSearchCriteria) -> Vec<(&'static str, Param)> {
    let name = criteria.name.as_deref().map(name_pattern);
    let category = criteria.category.as_ref().map(|c| c.to_lowercase());
    [
        name.map(|v| ("lower(name) LIKE ", Param::Text(v))),
        category.map(|v| ("lower(category) = ", Param::Text(v))),
        (criteria.min_price.clone()).map(|v| ("price >= ", Param::Decimal(v))),
        (criteria.max_price.clone()).map(|v| ("price <= ", Param::Decimal(v))),
        (criteria.active).map(|v| ("active = ", Param::Bool(v))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn filtered(select: &str, criteria: &ProductSearchCriteria) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(select);
    for (index, (condition, param)) in conditions(criteria).into_iter().enumerate() {
        query.push(if index == 0 { " WHERE " } else { " AND " });
        query.push(condition);
        bind(&mut query, param);
    }
    query
}

/// Filtri e ordinamento, con `id` come secondo criterio per una paginazione deterministica.
fn list_query(
    criteria: &ProductSearchCriteria,
    sort_by: Option<&str>,
    direction: SortDirection,
) -> QueryBuilder<Postgres> {
    let column = SortColumn::from_field(sort_by).column_name();
    let direction = match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    };
    let mut query = filtered(SELECT, criteria);
    query.push(format_args!(" ORDER BY {column} {direction}, id ASC"));
    query
}

/// `LIMIT` e `OFFSET` della pagina.
fn paging(page: &PageRequest) -> [Param; 2] {
    [
        Param::Int(i64::from(page.size())),
        Param::Int(page.offset()),
    ]
}

fn page_query(criteria: &ProductSearchCriteria, page: &PageRequest) -> QueryBuilder<Postgres> {
    let mut query = list_query(criteria, page.sort_by(), page.direction());
    let [limit, offset] = paging(page);
    query.push(" LIMIT ");
    bind(&mut query, limit);
    query.push(" OFFSET ");
    bind(&mut query, offset);
    query
}

fn count_query(criteria: &ProductSearchCriteria) -> QueryBuilder<Postgres> {
    filtered("SELECT COUNT(*) FROM product", criteria)
}

fn to_page(rows: Vec<ProductRow>, total: i64, page: &PageRequest) -> PageResult<Product> {
    let content = rows.into_iter().map(Product::from).collect();
    PageResult::new(content, total, page.page(), page.size())
}

fn insert_query(product: &Product) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new(
        "INSERT INTO product (sku, name, description, category, price, stock, active, \
         created_at, updated_at) VALUES (",
    );
    query
        .separated(", ")
        .push_bind(product.sku.clone())
        .push_bind(product.name.clone())
        .push_bind(product.description.clone())
        .push_bind(product.category.clone())
        .push_bind(product.price.clone())
        .push_bind(product.stock)
        .push_bind(product.active)
        .push_bind(product.created_at)
        .push_bind(product.updated_at);
    query.push(")").push(RETURNING);
    query
}

/// `id` e `created_at` non si modificano.
fn update_query(id: i64, product: &Product) -> QueryBuilder<Postgres> {
    let mut query = QueryBuilder::new("UPDATE product SET sku = ");
    query.push_bind(product.sku.clone());
    query.push(", name = ").push_bind(product.name.clone());
    query
        .push(", description = ")
        .push_bind(product.description.clone());
    query
        .push(", category = ")
        .push_bind(product.category.clone());
    query.push(", price = ").push_bind(product.price.clone());
    query.push(", stock = ").push_bind(product.stock);
    query.push(", active = ").push_bind(product.active);
    query.push(", updated_at = ").push_bind(product.updated_at);
    query.push(" WHERE id = ").push_bind(id).push(RETURNING);
    query
}

/// `None` dopo il commit.
type SharedTransaction = Arc<Mutex<Option<Transaction<'static, Postgres>>>>;

#[derive(Clone)]
enum Source {
    Pool(PgPool),
    Transaction(SharedTransaction),
}

enum Connection<'a> {
    Pooled(PoolConnection<Postgres>),
    Transaction(MappedMutexGuard<'a, PgConnection>),
}

impl Deref for Connection<'_> {
    type Target = PgConnection;

    fn deref(&self) -> &PgConnection {
        match self {
            Self::Pooled(connection) => connection,
            Self::Transaction(connection) => connection,
        }
    }
}

impl DerefMut for Connection<'_> {
    fn deref_mut(&mut self) -> &mut PgConnection {
        match self {
            Self::Pooled(connection) => connection,
            Self::Transaction(connection) => connection,
        }
    }
}

fn completed() -> DomainError {
    DomainError::IllegalState("Transaction already completed".into())
}

impl Source {
    async fn connection(&self) -> Result<Connection<'_>, DomainError> {
        match self {
            Self::Pool(pool) => pool
                .acquire()
                .await
                .map(Connection::Pooled)
                .map_err(DomainError::infrastructure),
            Self::Transaction(transaction) => {
                MutexGuard::try_map(transaction.lock().await, |open| {
                    open.as_mut().map(|transaction| &mut **transaction)
                })
                .map(Connection::Transaction)
                .map_err(|_| completed())
            }
        }
    }
}

pub struct SqlxProductRepository {
    source: Source,
}

impl SqlxProductRepository {
    /// Ogni operazione prende una connessione dal pool, fuori da transazioni esplicite.
    pub fn new(pool: PgPool) -> Self {
        Self {
            source: Source::Pool(pool),
        }
    }
}

async fn load_all(
    source: Source,
    criteria: ProductSearchCriteria,
    sort_by: Option<String>,
    direction: SortDirection,
) -> Result<Vec<Product>, DomainError> {
    let mut connection = source.connection().await?;
    let rows: Vec<ProductRow> = list_query(&criteria, sort_by.as_deref(), direction)
        .build_query_as()
        .fetch_all(&mut *connection)
        .await
        .map_err(DomainError::infrastructure)?;
    Ok(rows.into_iter().map(Product::from).collect())
}

#[async_trait]
impl ReactiveProductRepository for SqlxProductRepository {
    async fn search(
        &self,
        criteria: &ProductSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Product>, DomainError> {
        let mut connection = self.source.connection().await?;
        let rows = page_query(criteria, page)
            .build_query_as()
            .fetch_all(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)?;
        let total = count_query(criteria)
            .build_query_scalar()
            .fetch_one(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)?;
        Ok(to_page(rows, total, page))
    }

    /// Come l'originale: carica la lista e la emette a flusso.
    fn stream(
        &self,
        criteria: ProductSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Product, DomainError>> {
        stream::once(load_all(self.source.clone(), criteria, sort_by, direction))
            .map_ok(|products| stream::iter(products.into_iter().map(Ok)))
            .try_flatten()
            .boxed()
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Product>, DomainError> {
        let mut query = QueryBuilder::<Postgres>::new(SELECT);
        query.push(" WHERE id = ").push_bind(id);
        let mut connection = self.source.connection().await?;
        let row: Option<ProductRow> = query
            .build_query_as()
            .fetch_optional(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)?;
        Ok(row.map(Product::from))
    }

    async fn exists_by_sku(&self, sku: &str) -> Result<bool, DomainError> {
        let mut query =
            QueryBuilder::<Postgres>::new("SELECT EXISTS(SELECT 1 FROM product WHERE sku = ");
        query.push_bind(sku.to_owned()).push(")");
        let mut connection = self.source.connection().await?;
        query
            .build_query_scalar()
            .fetch_one(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)
    }

    async fn save(&self, product: &Product) -> Result<Product, DomainError> {
        let mut query = match product.id {
            None => insert_query(product),
            Some(id) => update_query(id, product),
        };
        let mut connection = self.source.connection().await?;
        let row: Option<ProductRow> = query
            .build_query_as()
            .fetch_optional(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)?;
        let row = match (row, product.id) {
            (Some(row), _) => row,
            (None, Some(id)) => return Err(DomainError::ProductNotFound(id)),
            (None, None) => {
                return Err(DomainError::IllegalState("Insert returned no row".into()));
            }
        };
        // La risposta riporta il prezzo ricevuto, con la sua scala, come l'entity gestita in Java
        Ok(Product {
            price: product.price.clone(),
            ..row.into()
        })
    }

    async fn delete_by_id(&self, id: i64) -> Result<bool, DomainError> {
        let mut query = QueryBuilder::<Postgres>::new("DELETE FROM product WHERE id = ");
        query.push_bind(id);
        let mut connection = self.source.connection().await?;
        let result = query
            .build()
            .execute(&mut *connection)
            .await
            .map_err(DomainError::infrastructure)?;
        Ok(result.rows_affected() > 0)
    }
}

/// Apre le transazioni delle scritture sui prodotti.
pub struct SqlxProductTransactions {
    pool: PgPool,
}

impl SqlxProductTransactions {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ReactiveProductTransactions for SqlxProductTransactions {
    async fn begin(&self) -> Result<Box<dyn ReactiveProductUnitOfWork>, DomainError> {
        let transaction = self
            .pool
            .begin()
            .await
            .map_err(DomainError::infrastructure)?;
        let transaction: SharedTransaction = Arc::new(Mutex::new(Some(transaction)));
        Ok(Box::new(SqlxProductUnitOfWork {
            products: SqlxProductRepository {
                source: Source::Transaction(transaction.clone()),
            },
            transaction,
        }))
    }
}

/// Rilasciata senza `commit`, la transazione SQLx esegue il rollback.
struct SqlxProductUnitOfWork {
    transaction: SharedTransaction,
    products: SqlxProductRepository,
}

#[async_trait]
impl ReactiveProductUnitOfWork for SqlxProductUnitOfWork {
    fn products(&self) -> &dyn ReactiveProductRepository {
        &self.products
    }

    async fn commit(self: Box<Self>) -> Result<(), DomainError> {
        let transaction = self.transaction.lock().await.take();
        transaction
            .ok_or_else(completed)?
            .commit()
            .await
            .map_err(DomainError::infrastructure)
    }
}

/// Porting di `ReactiveProductPersistenceAdapterUnitTest`: SQL, parametri e mappatura, senza database.
/// I casi che richiedono il database sono in `tests/database/reactive_product_persistence_adapter.rs`.
#[cfg(test)]
mod tests {
    use sqlx::SqlSafeStr;

    use super::*;

    fn sql(query: QueryBuilder<Postgres>) -> String {
        query.into_sql().into_sql_str().as_str().to_owned()
    }

    fn row(id: i64, sku: &str) -> ProductRow {
        let t0: DateTime<Utc> = "2026-01-01T10:00:00Z".parse().unwrap();
        ProductRow {
            id,
            sku: sku.into(),
            name: "Mouse".into(),
            description: None,
            category: "peripherals".into(),
            price: "19.90".parse().unwrap(),
            stock: 3,
            active: true,
            created_at: t0,
            updated_at: t0,
        }
    }

    #[test]
    fn search_with_filters_uses_shared_hql_and_pages() {
        let criteria = ProductSearchCriteria {
            category: Some("Peripherals".into()),
            ..Default::default()
        };
        let page = PageRequest::new(2, 10, Some("name".into()), SortDirection::Asc).unwrap();

        assert_eq!(
            conditions(&criteria),
            [("lower(category) = ", Param::Text("peripherals".into()))]
        );
        assert_eq!(paging(&page), [Param::Int(10), Param::Int(20)]);
        assert_eq!(
            sql(page_query(&criteria, &page)),
            format!(
                "{SELECT} WHERE lower(category) = $1 ORDER BY name ASC, id ASC LIMIT $2 OFFSET $3"
            )
        );
        assert_eq!(
            sql(count_query(&criteria)),
            "SELECT COUNT(*) FROM product WHERE lower(category) = $1"
        );

        let result = to_page(vec![row(1, "SKU-1")], 21, &page);

        assert_eq!(result.total_elements, 21);
        assert_eq!(result.content[0].sku, "SKU-1");
    }

    #[test]
    fn search_without_filters_uses_find_all() {
        let criteria = ProductSearchCriteria::default();
        let page = PageRequest::new(0, 20, None, SortDirection::Asc).unwrap();

        assert!(conditions(&criteria).is_empty());
        assert_eq!(
            sql(page_query(&criteria, &page)),
            format!("{SELECT} ORDER BY id ASC, id ASC LIMIT $1 OFFSET $2")
        );

        let result = to_page(Vec::new(), 0, &page);

        assert!(result.content.is_empty());
    }
}

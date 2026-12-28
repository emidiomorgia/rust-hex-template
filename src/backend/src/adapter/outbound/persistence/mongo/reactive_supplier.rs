//! Adapter di uscita: implementa `ReactiveSupplierRepository` con il driver MongoDB asincrono, sulla
//! stessa collection dello stack bloccante. Lista e conteggio partono insieme; lo stream usa il cursore.

use async_trait::async_trait;
use futures::stream::{self, BoxStream};
use futures::{StreamExt, TryStreamExt};
use mongodb::bson::{Bson, Document};
use mongodb::error::Result as MongoResult;
use mongodb::{Collection, Database};

use super::document::{SUPPLIER_COLLECTION, SupplierDocument};
use super::queries;
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::port::outbound::SupplierSearchCriteria;
use crate::application::port::outbound::reactive::ReactiveSupplierRepository;
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

/// Operazioni della collection usate dall'adapter: il confine che i test unitari sostituiscono.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
trait SupplierStore: Send + Sync {
    async fn find(
        &self,
        filter: Document,
        sort: Document,
        skip: u64,
        limit: i64,
    ) -> MongoResult<Vec<Document>>;
    /// La query parte solo quando lo stream viene consumato.
    fn stream(&self, filter: Document, sort: Document)
    -> BoxStream<'static, MongoResult<Document>>;
    async fn count(&self, filter: Document) -> MongoResult<u64>;
    async fn find_one(&self, filter: Document) -> MongoResult<Option<Document>>;
    /// Restituisce l'`_id` del documento inserito.
    async fn insert_one(&self, document: Document) -> MongoResult<Bson>;
    async fn replace_one(&self, filter: Document, document: Document) -> MongoResult<()>;
    /// Numero di documenti cancellati.
    async fn delete_one(&self, filter: Document) -> MongoResult<u64>;
}

#[async_trait]
impl SupplierStore for Collection<Document> {
    async fn find(
        &self,
        filter: Document,
        sort: Document,
        skip: u64,
        limit: i64,
    ) -> MongoResult<Vec<Document>> {
        Collection::find(self, filter)
            .sort(sort)
            .skip(skip)
            .limit(limit)
            .await?
            .try_collect()
            .await
    }

    fn stream(
        &self,
        filter: Document,
        sort: Document,
    ) -> BoxStream<'static, MongoResult<Document>> {
        let collection = self.clone();
        stream::once(async move { Collection::find(&collection, filter).sort(sort).await })
            .try_flatten()
            .boxed()
    }

    async fn count(&self, filter: Document) -> MongoResult<u64> {
        self.count_documents(filter).await
    }

    async fn find_one(&self, filter: Document) -> MongoResult<Option<Document>> {
        Collection::find_one(self, filter).await
    }

    async fn insert_one(&self, document: Document) -> MongoResult<Bson> {
        Collection::insert_one(self, document)
            .await
            .map(|result| result.inserted_id)
    }

    async fn replace_one(&self, filter: Document, document: Document) -> MongoResult<()> {
        Collection::replace_one(self, filter, document)
            .await
            .map(drop)
    }

    async fn delete_one(&self, filter: Document) -> MongoResult<u64> {
        Collection::delete_one(self, filter)
            .await
            .map(|result| result.deleted_count)
    }
}

pub struct ReactiveSupplierPersistenceAdapter {
    store: Box<dyn SupplierStore>,
}

impl ReactiveSupplierPersistenceAdapter {
    /// Gli indici li crea lo stack bloccante all'avvio.
    pub fn new(database: &Database) -> Self {
        Self {
            store: Box::new(database.collection::<Document>(SUPPLIER_COLLECTION)),
        }
    }

    async fn load(&self, id: &str) -> Result<Option<SupplierDocument>, DomainError> {
        let Some(id) = queries::to_object_id(id) else {
            return Ok(None);
        };
        self.store
            .find_one(queries::by_id(id))
            .await
            .map_err(store_error)?
            .map(|document| SupplierDocument::from_bson(&document))
            .transpose()
    }
}

fn store_error(error: mongodb::error::Error) -> DomainError {
    DomainError::infrastructure(error)
}

fn write_error(error: mongodb::error::Error, code: &str) -> DomainError {
    if queries::is_duplicate_key(&error) {
        DomainError::DuplicateSupplierCode(code.to_owned())
    } else {
        store_error(error)
    }
}

fn to_supplier(document: &Document) -> Result<Supplier, DomainError> {
    SupplierDocument::from_bson(document).map(|d| d.to_domain())
}

#[async_trait]
impl ReactiveSupplierRepository for ReactiveSupplierPersistenceAdapter {
    async fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError> {
        let filter = queries::to_filter(criteria)?;
        let (documents, total) = tokio::try_join!(
            self.store.find(
                filter.clone(),
                queries::to_sort(page),
                page.offset().unsigned_abs(),
                i64::from(page.size()),
            ),
            self.store.count(filter),
        )
        .map_err(store_error)?;
        let content = documents
            .iter()
            .map(to_supplier)
            .collect::<Result<Vec<_>, _>>()?;
        let total = i64::try_from(total).map_err(DomainError::infrastructure)?;
        Ok(PageResult::new(content, total, page.page(), page.size()))
    }

    fn stream(
        &self,
        criteria: SupplierSearchCriteria,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> BoxStream<'static, Result<Supplier, DomainError>> {
        // Della pagina serve solo l'ordinamento
        let query = queries::to_filter(&criteria).and_then(|filter| {
            let page = PageRequest::new(0, 1, sort_by, direction)?;
            Ok((filter, queries::to_sort(&page)))
        });
        match query {
            Ok((filter, sort)) => self
                .store
                .stream(filter, sort)
                .map(|item| to_supplier(&item.map_err(store_error)?))
                .boxed(),
            Err(error) => stream::iter([Err(error)]).boxed(),
        }
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError> {
        Ok(self.load(id).await?.map(|document| document.to_domain()))
    }

    async fn exists_by_code(&self, code: &str) -> Result<bool, DomainError> {
        let count = self
            .store
            .count(queries::by_code(code))
            .await
            .map_err(store_error)?;
        Ok(count > 0)
    }

    async fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError> {
        let document = match &supplier.id {
            None => {
                let mut document = SupplierDocument::default();
                document.copy_from(supplier);
                let id = self
                    .store
                    .insert_one(document.to_bson())
                    .await
                    .map_err(|e| write_error(e, &supplier.code))?;
                document.id = id.as_object_id();
                document
            }
            Some(id) => {
                // Niente dirty checking: il documento va riletto, aggiornato e riscritto
                let not_found = || DomainError::SupplierNotFound(id.clone());
                let mut document = self.load(id).await?.ok_or_else(not_found)?;
                let object_id = document.id.ok_or_else(not_found)?;
                document.copy_from(supplier);
                self.store
                    .replace_one(queries::by_id(object_id), document.to_bson())
                    .await
                    .map_err(|e| write_error(e, &supplier.code))?;
                document
            }
        };
        Ok(document.to_domain())
    }

    async fn delete_by_id(&self, id: &str) -> Result<bool, DomainError> {
        let Some(id) = queries::to_object_id(id) else {
            return Ok(false);
        };
        let deleted = self
            .store
            .delete_one(queries::by_id(id))
            .await
            .map_err(store_error)?;
        Ok(deleted > 0)
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use mockall::predicate::eq;
    use mongodb::bson::doc;
    use mongodb::bson::oid::ObjectId;

    use super::*;
    use crate::adapter::outbound::persistence::mongo::queries::tests::write_error;

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn id() -> ObjectId {
        ObjectId::parse_str("665f1c2e8a1b2c3d4e5f6789").unwrap()
    }

    fn adapter(store: MockSupplierStore) -> ReactiveSupplierPersistenceAdapter {
        ReactiveSupplierPersistenceAdapter {
            store: Box::new(store),
        }
    }

    fn document(id: ObjectId, code: &str) -> Document {
        SupplierDocument {
            id: Some(id),
            code: code.into(),
            name: "Periferiche Srl".into(),
            email: String::new(),
            country: "IT".into(),
            categories: vec!["audio".into()],
            active: true,
            created_at: Some(t0()),
            updated_at: Some(t0()),
        }
        .to_bson()
    }

    fn supplier(id: Option<String>) -> Supplier {
        Supplier {
            id,
            code: "SUP-1".into(),
            name: "Nuovo nome".into(),
            email: "a@example.com".into(),
            country: "FR".into(),
            categories: vec!["video".into()],
            active: false,
            created_at: t0(),
            updated_at: t0(),
        }
    }

    #[tokio::test]
    async fn search_combines_list_and_count() {
        let mut store = MockSupplierStore::new();
        store
            .expect_find()
            .returning(|_, _, _, _| Ok(vec![document(id(), "SUP-1")]));
        store.expect_count().returning(|_| Ok(7));

        let page = PageRequest::new(0, 5, Some("code".into()), SortDirection::Asc).unwrap();
        let result = adapter(store)
            .search(&SupplierSearchCriteria::default(), &page)
            .await
            .unwrap();

        assert_eq!(result.total_elements, 7);
        assert_eq!(result.content[0].id, Some(id().to_hex()));
    }

    #[tokio::test]
    async fn stream_maps_documents_from_the_cursor() {
        let mut store = MockSupplierStore::new();
        store.expect_stream().returning(|_, _| {
            stream::iter([
                Ok(document(id(), "SUP-1")),
                Ok(document(ObjectId::new(), "SUP-2")),
            ])
            .boxed()
        });

        let items: Vec<Supplier> = adapter(store)
            .stream(
                SupplierSearchCriteria::default(),
                Some("code".into()),
                SortDirection::Asc,
            )
            .try_collect()
            .await
            .unwrap();

        let codes: Vec<_> = items.iter().map(|s| s.code.as_str()).collect();
        assert_eq!(codes, ["SUP-1", "SUP-2"]);
    }

    #[tokio::test]
    async fn invalid_id_returns_empty_without_querying() {
        // Nessuna aspettativa: qualsiasi chiamata allo store farebbe fallire il test
        let adapter = adapter(MockSupplierStore::new());

        assert!(adapter.find_by_id("nope").await.unwrap().is_none());
        assert!(!adapter.delete_by_id("nope").await.unwrap());
    }

    #[tokio::test]
    async fn find_by_id_maps_document() {
        let mut store = MockSupplierStore::new();
        store
            .expect_find_one()
            .with(eq(doc! {"_id": id()}))
            .returning(|_| Ok(Some(document(id(), "SUP-1"))));

        let found = adapter(store).find_by_id(&id().to_hex()).await.unwrap();

        assert_eq!(found.unwrap().code, "SUP-1");
    }

    #[tokio::test]
    async fn save_new_supplier_persists() {
        let mut store = MockSupplierStore::new();
        store
            .expect_insert_one()
            .times(1)
            .returning(|_| Ok(Bson::ObjectId(id())));

        let saved = adapter(store).save(&supplier(None)).await.unwrap();

        assert_eq!(saved.id, Some(id().to_hex()));
    }

    #[tokio::test]
    async fn save_existing_supplier_reads_copies_and_updates() {
        let mut store = MockSupplierStore::new();
        store
            .expect_find_one()
            .with(eq(doc! {"_id": id()}))
            .returning(|_| Ok(Some(document(id(), "SUP-1"))));
        store
            .expect_replace_one()
            .withf(|filter, written| {
                let written = SupplierDocument::from_bson(written).unwrap();
                *filter == doc! {"_id": id()} && written.categories == ["video"]
            })
            .times(1)
            .returning(|_, _| Ok(()));

        let saved = adapter(store)
            .save(&supplier(Some(id().to_hex())))
            .await
            .unwrap();

        assert_eq!(saved.name, "Nuovo nome");
    }

    #[tokio::test]
    async fn save_missing_supplier_fails_with_not_found() {
        let mut store = MockSupplierStore::new();
        store
            .expect_find_one()
            .with(eq(doc! {"_id": id()}))
            .returning(|_| Ok(None));

        let error = adapter(store)
            .save(&supplier(Some(id().to_hex())))
            .await
            .unwrap_err();

        assert!(matches!(error, DomainError::SupplierNotFound(_)));
    }

    async fn insert_failing_with(code: i32) -> DomainError {
        let mut store = MockSupplierStore::new();
        store
            .expect_insert_one()
            .returning(move |_| Err(write_error(code, "write error")));
        adapter(store).save(&supplier(None)).await.unwrap_err()
    }

    #[tokio::test]
    async fn duplicate_key_failure_is_translated() {
        let error = insert_failing_with(11000).await;

        assert!(matches!(error, DomainError::DuplicateSupplierCode(code) if code == "SUP-1"));
    }

    #[tokio::test]
    async fn other_write_failures_are_propagated() {
        let DomainError::Infrastructure(source) = insert_failing_with(121).await else {
            panic!("errore inatteso");
        };

        assert!(source.downcast_ref::<mongodb::error::Error>().is_some());
    }
}

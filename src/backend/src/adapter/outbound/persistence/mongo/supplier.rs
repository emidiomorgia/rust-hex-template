//! Adapter di uscita: implementa `SupplierRepository` con il driver MongoDB sincrono.
//! Va usato solo da thread bloccanti.

use mongodb::bson::{Bson, Document};
use mongodb::error::Result as MongoResult;
use mongodb::sync::{Collection, Database};

use super::document::{SUPPLIER_COLLECTION, SupplierDocument};
use super::indexes::supplier_indexes;
use super::queries;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::outbound::{SupplierRepository, SupplierSearchCriteria};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

/// Operazioni della collection usate dall'adapter: il confine che i test unitari sostituiscono.
#[cfg_attr(test, mockall::automock)]
trait SupplierStore: Send + Sync {
    fn find(
        &self,
        filter: Document,
        sort: Document,
        skip: u64,
        limit: i64,
    ) -> MongoResult<Vec<Document>>;
    fn count(&self, filter: Document) -> MongoResult<u64>;
    fn find_one(&self, filter: Document) -> MongoResult<Option<Document>>;
    /// Restituisce l'`_id` del documento inserito.
    fn insert_one(&self, document: Document) -> MongoResult<Bson>;
    fn replace_one(&self, filter: Document, document: Document) -> MongoResult<()>;
    /// Numero di documenti cancellati.
    fn delete_one(&self, filter: Document) -> MongoResult<u64>;
}

impl SupplierStore for Collection<Document> {
    fn find(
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
            .run()?
            .collect()
    }

    fn count(&self, filter: Document) -> MongoResult<u64> {
        self.count_documents(filter).run()
    }

    fn find_one(&self, filter: Document) -> MongoResult<Option<Document>> {
        Collection::find_one(self, filter).run()
    }

    fn insert_one(&self, document: Document) -> MongoResult<Bson> {
        Collection::insert_one(self, document)
            .run()
            .map(|result| result.inserted_id)
    }

    fn replace_one(&self, filter: Document, document: Document) -> MongoResult<()> {
        Collection::replace_one(self, filter, document)
            .run()
            .map(drop)
    }

    fn delete_one(&self, filter: Document) -> MongoResult<u64> {
        Collection::delete_one(self, filter)
            .run()
            .map(|result| result.deleted_count)
    }
}

pub struct SupplierPersistenceAdapter {
    store: Box<dyn SupplierStore>,
}

impl SupplierPersistenceAdapter {
    pub fn new(database: &Database) -> Self {
        Self {
            store: Box::new(database.collection::<Document>(SUPPLIER_COLLECTION)),
        }
    }

    /// Crea gli indici, compreso quello unique sul codice.
    pub fn create_indexes(database: &Database) -> Result<(), DomainError> {
        let collection = database.collection::<Document>(SUPPLIER_COLLECTION);
        for index in supplier_indexes() {
            collection.create_index(index).run().map_err(store_error)?;
        }
        Ok(())
    }

    fn load(&self, id: &str) -> Result<Option<SupplierDocument>, DomainError> {
        let Some(id) = queries::to_object_id(id) else {
            return Ok(None);
        };
        self.store
            .find_one(queries::by_id(id))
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

impl SupplierRepository for SupplierPersistenceAdapter {
    fn search(
        &self,
        criteria: &SupplierSearchCriteria,
        page: &PageRequest,
    ) -> Result<PageResult<Supplier>, DomainError> {
        let filter = queries::to_filter(criteria)?;
        let content = self
            .store
            .find(
                filter.clone(),
                queries::to_sort(page),
                page.offset().unsigned_abs(),
                i64::from(page.size()),
            )
            .map_err(store_error)?
            .iter()
            .map(|document| SupplierDocument::from_bson(document).map(|d| d.to_domain()))
            .collect::<Result<Vec<_>, _>>()?;
        let total = self.store.count(filter).map_err(store_error)?;
        let total = i64::try_from(total).map_err(DomainError::infrastructure)?;
        Ok(PageResult::new(content, total, page.page(), page.size()))
    }

    fn find_by_id(&self, id: &str) -> Result<Option<Supplier>, DomainError> {
        Ok(self.load(id)?.map(|document| document.to_domain()))
    }

    fn exists_by_code(&self, code: &str) -> Result<bool, DomainError> {
        let count = self
            .store
            .count(queries::by_code(code))
            .map_err(store_error)?;
        Ok(count > 0)
    }

    fn save(&self, supplier: &Supplier) -> Result<Supplier, DomainError> {
        let document = match &supplier.id {
            None => {
                let mut document = SupplierDocument::default();
                document.copy_from(supplier);
                let id = self
                    .store
                    .insert_one(document.to_bson())
                    .map_err(|e| write_error(e, &supplier.code))?;
                document.id = id.as_object_id();
                document
            }
            Some(id) => {
                let not_found = || DomainError::SupplierNotFound(id.clone());
                let mut document = self.load(id)?.ok_or_else(not_found)?;
                let object_id = document.id.ok_or_else(not_found)?;
                document.copy_from(supplier);
                self.store
                    .replace_one(queries::by_id(object_id), document.to_bson())
                    .map_err(|e| write_error(e, &supplier.code))?;
                document
            }
        };
        Ok(document.to_domain())
    }

    fn delete_by_id(&self, id: &str) -> Result<bool, DomainError> {
        let Some(id) = queries::to_object_id(id) else {
            return Ok(false);
        };
        let deleted = self
            .store
            .delete_one(queries::by_id(id))
            .map_err(store_error)?;
        Ok(deleted > 0)
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use mockall::predicate::eq;
    use mongodb::bson::oid::ObjectId;
    use mongodb::bson::{Regex, doc};

    use super::*;
    use crate::adapter::outbound::persistence::mongo::queries::tests::write_error;
    use crate::application::pagination::SortDirection;

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    fn t1() -> DateTime<Utc> {
        "2026-01-02T10:00:00Z".parse().unwrap()
    }

    fn adapter(store: MockSupplierStore) -> SupplierPersistenceAdapter {
        SupplierPersistenceAdapter {
            store: Box::new(store),
        }
    }

    fn document(id: ObjectId, code: &str, name: &str) -> Document {
        SupplierDocument {
            id: Some(id),
            code: code.into(),
            name: name.into(),
            email: format!("{}@example.com", code.to_lowercase()),
            country: "IT".into(),
            categories: vec!["audio".into()],
            active: true,
            created_at: Some(t0()),
            updated_at: Some(t0()),
        }
        .to_bson()
    }

    fn supplier(
        id: Option<&str>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Supplier {
        Supplier {
            id: id.map(str::to_owned),
            code: "SUP-1".into(),
            name: "Periferiche Srl".into(),
            email: "a@b.it".into(),
            country: "FR".into(),
            categories: vec!["video".into()],
            active: false,
            created_at,
            updated_at,
        }
    }

    mod search {
        use super::*;

        fn page(page: i32, size: i32, sort_by: &str, direction: SortDirection) -> PageRequest {
            PageRequest::new(page, size, Some(sort_by.into()), direction).unwrap()
        }

        /// Esegue la ricerca su uno store vuoto che si aspetta esattamente quel filtro e ordinamento.
        fn verify(
            criteria: SupplierSearchCriteria,
            request: PageRequest,
            filter: Document,
            sort: Document,
        ) {
            let mut store = MockSupplierStore::new();
            store
                .expect_find()
                .with(eq(filter.clone()), eq(sort), eq(0), eq(20))
                .times(1)
                .returning(|_, _, _, _| Ok(vec![]));
            store.expect_count().with(eq(filter)).returning(|_| Ok(0));

            adapter(store).search(&criteria, &request).unwrap();
        }

        #[test]
        fn without_criteria_uses_empty_filter() {
            verify(
                SupplierSearchCriteria::default(),
                page(0, 20, "name", SortDirection::Asc),
                doc! {},
                doc! {"name": 1, "_id": 1},
            );
        }

        #[test]
        fn all_criteria_build_bson_filter_with_quoted_regex() {
            let criteria = SupplierSearchCriteria {
                name: Some("peri.*".into()),
                country: Some("IT".into()),
                category: Some("audio".into()),
                active: Some(true),
            };
            let regex = Regex {
                pattern: r"peri\.\*".to_owned().try_into().unwrap(),
                options: "i".to_owned().try_into().unwrap(),
            };
            verify(
                criteria,
                page(0, 20, "name", SortDirection::Asc),
                doc! {"$and": [
                    {"name": Bson::RegularExpression(regex)},
                    {"country": "IT"},
                    {"categories": "audio"},
                    {"active": true},
                ]},
                doc! {"name": 1, "_id": 1},
            );
        }

        #[test]
        fn desc_direction_on_whitelisted_field() {
            verify(
                SupplierSearchCriteria::default(),
                page(0, 20, "code", SortDirection::Desc),
                doc! {},
                doc! {"code": -1, "_id": 1},
            );
        }

        #[test]
        fn unknown_sort_field_falls_back_to_id() {
            verify(
                SupplierSearchCriteria::default(),
                page(0, 20, "$where", SortDirection::Asc),
                doc! {},
                doc! {"_id": 1},
            );
        }

        #[test]
        fn applies_page_and_maps_documents_with_total() {
            let id1 = ObjectId::new();
            let rows = vec![
                document(id1, "A-1", "Primo"),
                document(ObjectId::new(), "A-2", "Secondo"),
            ];
            let mut store = MockSupplierStore::new();
            store
                .expect_find()
                .withf(|_, _, skip, limit| (*skip, *limit) == (20, 10))
                .times(1)
                .return_once(move |_, _, _, _| Ok(rows));
            store.expect_count().returning(|_| Ok(42));

            let result = adapter(store)
                .search(
                    &SupplierSearchCriteria::default(),
                    &page(2, 10, "name", SortDirection::Asc),
                )
                .unwrap();

            assert_eq!(result.total_elements, 42);
            assert_eq!(result.total_pages(), 5);
            let codes: Vec<_> = result.content.iter().map(|s| s.code.as_str()).collect();
            assert_eq!(codes, ["A-1", "A-2"]);
            assert_eq!(result.content[0].id, Some(id1.to_hex()));
        }
    }

    mod save {
        use super::*;

        #[test]
        fn insert_persists_new_document_and_returns_generated_id() {
            let generated = ObjectId::new();
            let mut store = MockSupplierStore::new();
            store
                .expect_insert_one()
                .withf(|d| {
                    let written = SupplierDocument::from_bson(d).unwrap();
                    !d.contains_key("_id")
                        && written.code == "SUP-1"
                        && written.categories == ["video"]
                        && written.created_at == Some(t0())
                })
                .times(1)
                .returning(move |_| Ok(Bson::ObjectId(generated)));
            store.expect_replace_one().never();

            let saved = adapter(store).save(&supplier(None, t0(), t0())).unwrap();

            assert_eq!(saved.id, Some(generated.to_hex()));
        }

        #[test]
        fn update_rewrites_existing_document_and_keeps_created_at() {
            let id = ObjectId::new();
            let mut store = MockSupplierStore::new();
            store
                .expect_find_one()
                .with(eq(doc! {"_id": id}))
                .returning(move |_| Ok(Some(document(id, "OLD", "Vecchio"))));
            store
                .expect_replace_one()
                .withf(move |filter, d| {
                    let written = SupplierDocument::from_bson(d).unwrap();
                    *filter == doc! {"_id": id}
                        && written.id == Some(id)
                        && written.code == "SUP-1"
                        && written.country == "FR"
                        && written.categories == ["video"]
                        && written.created_at == Some(t0())
                        && written.updated_at == Some(t1())
                })
                .times(1)
                .returning(|_, _| Ok(()));
            store.expect_insert_one().never();

            let saved = adapter(store)
                .save(&supplier(Some(&id.to_hex()), t1(), t1()))
                .unwrap();

            assert_eq!(saved.created_at, t0());
        }

        #[test]
        fn update_of_missing_document_throws() {
            let id = ObjectId::new().to_hex();
            let mut store = MockSupplierStore::new();
            store.expect_find_one().returning(|_| Ok(None));
            store.expect_replace_one().never();

            let error = adapter(store)
                .save(&supplier(Some(&id), t0(), t0()))
                .unwrap_err();

            assert!(matches!(error, DomainError::SupplierNotFound(missing) if missing == id));
        }

        #[test]
        fn update_with_malformed_id_throws_not_found_without_querying() {
            // Nessuna aspettativa: qualsiasi chiamata allo store farebbe fallire il test
            let error = adapter(MockSupplierStore::new())
                .save(&supplier(Some("not-an-object-id"), t0(), t0()))
                .unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }

        fn insert_failing_with(code: i32, message: &'static str) -> DomainError {
            let mut store = MockSupplierStore::new();
            store
                .expect_insert_one()
                .returning(move |_| Err(write_error(code, message)));
            adapter(store)
                .save(&supplier(None, t0(), t0()))
                .unwrap_err()
        }

        #[test]
        fn duplicate_key_error_is_translated() {
            let error = insert_failing_with(11000, "E11000 duplicate key");
            assert!(matches!(error, DomainError::DuplicateSupplierCode(code) if code == "SUP-1"));
        }

        #[test]
        fn other_write_errors_are_propagated() {
            let error = insert_failing_with(121, "validation failed");
            let DomainError::Infrastructure(source) = error else {
                panic!("errore inatteso: {error:?}");
            };
            assert!(source.downcast_ref::<mongodb::error::Error>().is_some());
        }
    }

    mod lookup {
        use super::*;

        #[test]
        fn find_by_id_converts_string_to_object_id() {
            let id = ObjectId::new();
            let mut store = MockSupplierStore::new();
            store
                .expect_find_one()
                .with(eq(doc! {"_id": id}))
                .returning(move |_| Ok(Some(document(id, "A-1", "Primo"))));

            let found = adapter(store).find_by_id(&id.to_hex()).unwrap().unwrap();

            assert_eq!(found.id, Some(id.to_hex()));
            assert_eq!(found.code, "A-1");
        }

        #[test]
        fn find_by_malformed_id_returns_empty_without_querying() {
            let adapter = adapter(MockSupplierStore::new());
            assert!(adapter.find_by_id("42").unwrap().is_none());
            assert!(adapter.find_by_id("").unwrap().is_none());
        }

        #[test]
        fn exists_by_code_counts_with_equality_filter() {
            let mut store = MockSupplierStore::new();
            store
                .expect_count()
                .with(eq(doc! {"code": "A-1"}))
                .times(1)
                .returning(|_| Ok(1));

            assert!(adapter(store).exists_by_code("A-1").unwrap());
        }

        #[test]
        fn delete_by_id_delegates_and_tolerates_malformed_id() {
            let id = ObjectId::new();
            let mut store = MockSupplierStore::new();
            store
                .expect_delete_one()
                .with(eq(doc! {"_id": id}))
                .times(1)
                .returning(|_| Ok(1));
            let adapter = adapter(store);

            assert!(adapter.delete_by_id(&id.to_hex()).unwrap());
            assert!(!adapter.delete_by_id("malformed").unwrap());
        }
    }
}

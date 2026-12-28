//! Porting di `ReactiveSupplierPersistenceAdapterTest`: adapter asincrono contro un MongoDB reale,
//! sulla stessa collection dello stack bloccante.

use catalog::adapter::outbound::persistence::mongo::document::SUPPLIER_COLLECTION;
use catalog::adapter::outbound::persistence::mongo::reactive_supplier::ReactiveSupplierPersistenceAdapter;
use catalog::adapter::outbound::persistence::mongo::supplier::SupplierPersistenceAdapter;
use catalog::application::pagination::{PageRequest, SortDirection};
use catalog::application::port::outbound::SupplierSearchCriteria;
use catalog::application::port::outbound::reactive::ReactiveSupplierRepository;
use catalog::domain::exception::DomainError;
use catalog::domain::model::Supplier;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::bson::oid::ObjectId;
use mongodb::bson::{Document, doc};

use crate::support::{async_mongo, sync_mongo, unique};

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

/// La categoria univoca isola le ricerche e permette la pulizia al termine del test.
struct Fixture {
    adapter: ReactiveSupplierPersistenceAdapter,
    tag: String,
}

/// Il driver sincrono non si puo' chiamare da un task async: serve un thread a parte.
fn on_sync_mongo(work: impl FnOnce(mongodb::sync::Database) + Send + 'static) {
    let outcome = std::thread::spawn(move || work(sync_mongo())).join();
    // Senza panic: la pulizia puo' avvenire mentre il test sta gia' fallendo
    if outcome.is_err() && !std::thread::panicking() {
        panic!("operazione MongoDB fallita");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let tag = self.tag.clone();
        on_sync_mongo(move |database| {
            let _ = database
                .collection::<Document>(SUPPLIER_COLLECTION)
                .delete_many(doc! {"categories": tag})
                .run();
        });
    }
}

async fn fixture() -> Fixture {
    let database = async_mongo().await;
    // Gli indici li crea lo stack bloccante
    on_sync_mongo(|database| {
        SupplierPersistenceAdapter::create_indexes(&database).expect("indexes");
    });
    Fixture {
        adapter: ReactiveSupplierPersistenceAdapter::new(&database),
        tag: unique("rtag").to_lowercase(),
    }
}

impl Fixture {
    fn new_supplier(&self, code: &str, name: &str, active: bool) -> Supplier {
        Supplier {
            id: None,
            code: code.into(),
            name: name.into(),
            email: format!("{}@example.com", code.to_lowercase()),
            country: "IT".into(),
            categories: vec![self.tag.clone()],
            active,
            created_at: t0(),
            updated_at: t0(),
        }
    }

    async fn save(&self, supplier: &Supplier) -> Supplier {
        self.adapter.save(supplier).await.unwrap()
    }

    async fn find(&self, id: &str) -> Option<Supplier> {
        self.adapter.find_by_id(id).await.unwrap()
    }
}

#[tokio::test]
async fn save_insert_and_find_by_id() {
    let f = fixture().await;
    let saved = f
        .save(&f.new_supplier(&unique("SUP"), "Periferiche Srl", true))
        .await;
    let id = saved.id.expect("id");

    assert!(ObjectId::parse_str(&id).is_ok());
    assert_eq!(f.find(&id).await.unwrap().name, "Periferiche Srl");
}

#[tokio::test]
async fn save_update_rewrites_document() {
    let f = fixture().await;
    let mut saved = f
        .save(&f.new_supplier(&unique("SUP"), "Vecchio", true))
        .await;
    saved.name = "Nuovo".into();

    f.save(&saved).await;

    let id = saved.id.expect("id");
    assert_eq!(f.find(&id).await.unwrap().name, "Nuovo");
}

#[tokio::test]
async fn duplicate_code_is_translated_by_the_unique_index() {
    let f = fixture().await;
    let code = unique("SUP");
    f.save(&f.new_supplier(&code, "Primo", true)).await;

    let error = f
        .adapter
        .save(&f.new_supplier(&code, "Secondo", true))
        .await
        .unwrap_err();

    assert!(matches!(error, DomainError::DuplicateSupplierCode(_)));
}

#[tokio::test]
async fn exists_and_delete() {
    let f = fixture().await;
    let code = unique("SUP");
    let saved = f.save(&f.new_supplier(&code, "Periferiche", true)).await;
    let id = saved.id.expect("id");

    assert!(f.adapter.exists_by_code(&code).await.unwrap());
    assert!(f.adapter.delete_by_id(&id).await.unwrap());
    assert!(!f.adapter.exists_by_code(&code).await.unwrap());
    assert!(!f.adapter.delete_by_id(&id).await.unwrap());
}

#[tokio::test]
async fn search_and_stream_on_the_same_filters() {
    let f = fixture().await;
    f.save(&f.new_supplier(&unique("B"), "Bravo", true)).await;
    f.save(&f.new_supplier(&unique("A"), "Alfa", true)).await;
    f.save(&f.new_supplier(&unique("C"), "Charlie", false))
        .await;
    let criteria = SupplierSearchCriteria {
        name: None,
        country: Some("IT".into()),
        category: Some(f.tag.clone()),
        active: Some(true),
    };

    let request = PageRequest::new(0, 1, Some("name".into()), SortDirection::Asc).unwrap();
    let page = f.adapter.search(&criteria, &request).await.unwrap();
    assert_eq!(page.total_elements, 2);
    assert_eq!(page.content[0].name, "Alfa");

    let streamed: Vec<Supplier> = f
        .adapter
        .stream(criteria, Some("name".into()), SortDirection::Desc)
        .try_collect()
        .await
        .unwrap();
    let names: Vec<_> = streamed.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Bravo", "Alfa"]);
}

#[tokio::test]
async fn invalid_id_is_not_found() {
    let f = fixture().await;
    assert!(f.find("nope").await.is_none());
}

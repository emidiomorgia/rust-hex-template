//! Test aggiuntivi: lock ottimistico e rollback, che in Java erano a carico di Hibernate e JTA.

use catalog::adapter::outbound::persistence::postgres::diesel::PgPool;
use catalog::adapter::outbound::persistence::postgres::diesel::reservation::{
    DieselReservationReadRepository, DieselReservationUnitOfWork,
};
use catalog::application::cqs::UnitOfWork;
use catalog::application::pagination::{PageRequest, SortDirection};
use catalog::application::reservation::port::{ReservationReadRepository, ReservationUnitOfWork};
use catalog::domain::exception::DomainError;
use catalog::domain::reservation::{StockItem, StockReservation};
use chrono::Utc;
use uuid::Uuid;

use crate::support::{diesel_pool, unique};

fn begin(pool: &PgPool) -> DieselReservationUnitOfWork {
    DieselReservationUnitOfWork::begin(pool).unwrap()
}

fn register(pool: &PgPool, sku: &str) {
    let tx = begin(pool);
    let mut item = StockItem::register(sku.into(), "Mouse".into(), 100, Utc::now()).unwrap();
    tx.stock_items().save(&mut item).unwrap();
    tx.commit().unwrap();
}

#[test]
fn stale_version_is_rejected_even_after_a_second_read() {
    let pool = diesel_pool();
    let sku = unique("SKU");
    register(&pool, &sku);

    let slow = begin(&pool);
    slow.stock_items().find_by_sku(&sku).unwrap();

    let fast = begin(&pool);
    let mut item = fast.stock_items().find_by_sku(&sku).unwrap().unwrap();
    item.allocate(10, Utc::now()).unwrap();
    fast.stock_items().save(&mut item).unwrap();
    fast.commit().unwrap();

    // La rilettura vede i dati nuovi, ma vale la versione della prima lettura
    let mut item = slow.stock_items().find_by_sku(&sku).unwrap().unwrap();
    assert_eq!(item.allocated(), 10);
    item.allocate(5, Utc::now()).unwrap();
    let error = slow.stock_items().save(&mut item).unwrap_err();
    assert!(
        matches!(error, DomainError::ConcurrentUpdate { .. }),
        "{error}"
    );
}

#[test]
fn an_aggregate_can_be_saved_twice_in_the_same_transaction() {
    let pool = diesel_pool();
    let sku = unique("SKU");
    register(&pool, &sku);
    let tx = begin(&pool);
    let mut item = tx.stock_items().find_by_sku(&sku).unwrap().unwrap();
    item.allocate(10, Utc::now()).unwrap();
    tx.stock_items().save(&mut item).unwrap();
    item.release(4, Utc::now()).unwrap();
    tx.stock_items().save(&mut item).unwrap();
    tx.commit().unwrap();
    let view = DieselReservationReadRepository::new(pool).find_stock_item(&sku);
    assert_eq!(view.unwrap().unwrap().allocated, 6);
}

#[test]
fn concurrent_registration_of_the_same_sku_is_a_duplicate() {
    let pool = diesel_pool();
    let sku = unique("SKU");
    let tx = begin(&pool);
    // Il controllo dell'handler non trova nulla; subito dopo un'altra richiesta registra lo stesso SKU
    assert!(tx.stock_items().find_by_sku(&sku).unwrap().is_none());
    let mut item = StockItem::register(sku.clone(), "Mouse".into(), 1, Utc::now()).unwrap();
    let other = begin(&pool);
    let mut same = StockItem::register(sku, "Mouse".into(), 1, Utc::now()).unwrap();
    // La versione assente va letta prima del commit dell'altra transazione
    let blocked = std::thread::scope(|scope| {
        other.stock_items().save(&mut same).unwrap();
        let insert = scope.spawn(|| tx.stock_items().save(&mut item));
        std::thread::sleep(std::time::Duration::from_millis(200));
        other.commit().unwrap();
        insert.join().unwrap()
    });
    let error = blocked.unwrap_err();
    assert!(
        matches!(error, DomainError::DuplicateStockItem(_)),
        "{error}"
    );
}

#[test]
fn dropping_without_commit_rolls_back() {
    let pool = diesel_pool();
    let sku = unique("SKU");
    {
        let tx = begin(&pool);
        let mut item = StockItem::register(sku.clone(), "Mouse".into(), 1, Utc::now()).unwrap();
        tx.stock_items().save(&mut item).unwrap();
    }
    let view = DieselReservationReadRepository::new(pool).find_stock_item(&sku);
    assert!(view.unwrap().is_none());
}

#[test]
fn search_treats_like_wildcards_as_plain_text() {
    let pool = diesel_pool();
    let suffix = unique("x");
    let with_underscore = format!("A_{suffix}");
    for sku in [&with_underscore, &format!("AB{suffix}")] {
        register(&pool, sku);
    }
    let tx = begin(&pool);
    let now = Utc::now();
    let mut reservation = StockReservation::rehydrate(
        Uuid::new_v4(),
        with_underscore.clone(),
        "C_1".into(),
        3,
        None,
        now,
        now,
    );
    tx.reservations().save(&mut reservation).unwrap();
    tx.commit().unwrap();

    let repository = DieselReservationReadRepository::new(pool);
    let page = PageRequest::new(0, 10, Some("quantity".into()), SortDirection::Desc).unwrap();
    let items = repository
        .search_stock_items(Some(&format!("a_{suffix}")), &page)
        .unwrap();
    assert_eq!(items.total_elements, 1);
    assert_eq!(items.content[0].sku, with_underscore);
    let found = repository
        .search_reservations(Some(&with_underscore), Some("c_"), &page)
        .unwrap();
    assert_eq!(found.total_elements, 1);
    assert_eq!(found.content[0].product_name, "Mouse");
}

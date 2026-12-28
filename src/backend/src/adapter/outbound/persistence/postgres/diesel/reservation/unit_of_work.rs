use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error};
use uuid::Uuid;

use crate::adapter::outbound::persistence::postgres::diesel::schema::{
    stock_item, stock_reservation,
};
use crate::adapter::outbound::persistence::postgres::diesel::{
    DieselTransaction, PgPool, db_error,
};
use crate::application::cqs::{UnitOfWork, UnitOfWorkFactory};
use crate::application::port::outbound::TransactionSynchronizations;
use crate::application::reservation::port::ReservationUnitOfWork;
use crate::domain::exception::DomainError;
use crate::domain::reservation::{
    StockItem, StockItemRepository, StockReservation, StockReservationRepository,
};
use crate::domain::shared::{AggregateRoot, DomainEvent};

/// Unit of work dei command sulle prenotazioni.
///
/// Conserva la **prima** versione letta di ogni aggregato, come farebbe la sessione Hibernate: se nel frattempo
/// un'altra transazione lo ha modificato, il salvataggio non trova piu' quella versione e fallisce. Una
/// rilettura non la sostituisce, altrimenti la quota verificata da `ReservationPolicy` non sarebbe protetta.
pub struct DieselReservationUnitOfWork {
    transaction: Arc<DieselTransaction>,
    stock_item_versions: Mutex<HashMap<String, i64>>,
    reservation_versions: Mutex<HashMap<Uuid, i64>>,
    events: Mutex<VecDeque<Box<dyn DomainEvent>>>,
}

pub struct DieselReservationUnitOfWorkFactory(pub PgPool);

impl UnitOfWorkFactory<dyn ReservationUnitOfWork> for DieselReservationUnitOfWorkFactory {
    fn begin(&self) -> Result<Arc<dyn ReservationUnitOfWork>, DomainError> {
        Ok(Arc::new(DieselReservationUnitOfWork::begin(&self.0)?))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stock_item, check_for_backend(diesel::pg::Pg))]
struct StockItemRow {
    sku: String,
    product_name: String,
    on_hand: i32,
    allocated: i32,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stock_reservation, check_for_backend(diesel::pg::Pg))]
struct StockReservationRow {
    id: Uuid,
    sku: String,
    customer_code: String,
    quantity: i32,
    note: Option<String>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl DieselReservationUnitOfWork {
    pub fn begin(pool: &PgPool) -> Result<Self, DomainError> {
        Ok(Self {
            transaction: DieselTransaction::begin(pool)?,
            stock_item_versions: Mutex::default(),
            reservation_versions: Mutex::default(),
            events: Mutex::default(),
        })
    }

    fn collect_from(&self, aggregate: &mut impl AggregateRoot) {
        lock(&self.events).extend(aggregate.pull_domain_events());
    }

    /// Versione gia' nota alla transazione; se l'aggregato non e' ancora stato letto, la legge ora.
    fn stock_item_version(&self, sku: &str) -> Result<Option<i64>, DomainError> {
        let known = lock(&self.stock_item_versions).get(sku).copied();
        if known.is_none() {
            StockItemRepository::find_by_sku(self, sku)?;
        }
        Ok(lock(&self.stock_item_versions).get(sku).copied())
    }

    fn reservation_version(&self, id: Uuid) -> Result<Option<i64>, DomainError> {
        let known = lock(&self.reservation_versions).get(&id).copied();
        if known.is_none() {
            StockReservationRepository::find_by_id(self, id)?;
        }
        Ok(lock(&self.reservation_versions).get(&id).copied())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl StockItemRepository for DieselReservationUnitOfWork {
    fn find_by_sku(&self, sku: &str) -> Result<Option<StockItem>, DomainError> {
        let row = self.transaction.with(|connection| {
            stock_item::table
                .find(sku)
                .select(StockItemRow::as_select())
                .first(connection)
                .optional()
                .map_err(db_error)
        })?;
        Ok(row.map(|row| {
            lock(&self.stock_item_versions)
                .entry(row.sku.clone())
                .or_insert(row.version);
            StockItem::rehydrate(
                row.sku,
                row.product_name,
                row.on_hand,
                row.allocated,
                row.created_at,
                row.updated_at,
            )
        }))
    }

    fn save(&self, item: &mut StockItem) -> Result<(), DomainError> {
        let version = match self.stock_item_version(item.sku())? {
            Some(version) => {
                let updated = self.transaction.with(|connection| {
                    diesel::update(stock_item::table.find(item.sku()))
                        .filter(stock_item::version.eq(version))
                        .set((
                            stock_item::product_name.eq(item.product_name()),
                            stock_item::on_hand.eq(item.on_hand()),
                            stock_item::allocated.eq(item.allocated()),
                            stock_item::version.eq(version + 1),
                            stock_item::updated_at.eq(item.updated_at()),
                        ))
                        .execute(connection)
                        .map_err(db_error)
                })?;
                if updated == 0 {
                    return Err(concurrent_update("Stock item", item.sku()));
                }
                version + 1
            }
            None => {
                let row = StockItemRow {
                    sku: item.sku().to_owned(),
                    product_name: item.product_name().to_owned(),
                    on_hand: item.on_hand(),
                    allocated: item.allocated(),
                    version: 0,
                    created_at: item.created_at(),
                    updated_at: item.updated_at(),
                };
                self.transaction.with(|connection| {
                    diesel::insert_into(stock_item::table)
                        .values(row)
                        .execute(connection)
                        .map_err(|error| match error {
                            // Registrazione concorrente dello stesso SKU, sfuggita al controllo dell'handler
                            Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
                                DomainError::DuplicateStockItem(item.sku().to_owned())
                            }
                            other => db_error(other),
                        })
                })?;
                0
            }
        };
        lock(&self.stock_item_versions).insert(item.sku().to_owned(), version);
        self.collect_from(item);
        Ok(())
    }
}

impl StockReservationRepository for DieselReservationUnitOfWork {
    fn find_by_id(&self, id: Uuid) -> Result<Option<StockReservation>, DomainError> {
        let row = self.transaction.with(|connection| {
            stock_reservation::table
                .find(id)
                .select(StockReservationRow::as_select())
                .first(connection)
                .optional()
                .map_err(db_error)
        })?;
        Ok(row.map(|row| {
            lock(&self.reservation_versions)
                .entry(row.id)
                .or_insert(row.version);
            StockReservation::rehydrate(
                row.id,
                row.sku,
                row.customer_code,
                row.quantity,
                row.note,
                row.created_at,
                row.updated_at,
            )
        }))
    }

    fn sum_reserved_quantity(
        &self,
        sku: &str,
        customer_code: &str,
        excluded_reservation_id: Uuid,
    ) -> Result<i64, DomainError> {
        let sum: Option<i64> = self.transaction.with(|connection| {
            stock_reservation::table
                .filter(stock_reservation::sku.eq(sku))
                .filter(stock_reservation::customer_code.eq(customer_code))
                .filter(stock_reservation::id.ne(excluded_reservation_id))
                .select(diesel::dsl::sum(stock_reservation::quantity))
                .first(connection)
                .map_err(db_error)
        })?;
        Ok(sum.unwrap_or(0))
    }

    fn save(&self, reservation: &mut StockReservation) -> Result<(), DomainError> {
        let id = reservation.id();
        let version = match self.reservation_version(id)? {
            Some(version) => {
                let updated = self.transaction.with(|connection| {
                    diesel::update(stock_reservation::table.find(id))
                        .filter(stock_reservation::version.eq(version))
                        .set((
                            stock_reservation::quantity.eq(reservation.quantity()),
                            stock_reservation::note.eq(reservation.note()),
                            stock_reservation::version.eq(version + 1),
                            stock_reservation::updated_at.eq(reservation.updated_at()),
                        ))
                        .execute(connection)
                        .map_err(db_error)
                })?;
                if updated == 0 {
                    return Err(concurrent_update("Reservation", id));
                }
                version + 1
            }
            None => {
                let row = StockReservationRow {
                    id,
                    sku: reservation.sku().to_owned(),
                    customer_code: reservation.customer_code().to_owned(),
                    quantity: reservation.quantity(),
                    note: reservation.note().map(str::to_owned),
                    version: 0,
                    created_at: reservation.created_at(),
                    updated_at: reservation.updated_at(),
                };
                self.transaction.with(|connection| {
                    diesel::insert_into(stock_reservation::table)
                        .values(row)
                        .execute(connection)
                        .map_err(db_error)
                })?;
                0
            }
        };
        lock(&self.reservation_versions).insert(id, version);
        self.collect_from(reservation);
        Ok(())
    }

    fn delete(&self, reservation: &mut StockReservation) -> Result<(), DomainError> {
        let id = reservation.id();
        if let Some(version) = self.reservation_version(id)? {
            let deleted = self.transaction.with(|connection| {
                diesel::delete(stock_reservation::table.find(id))
                    .filter(stock_reservation::version.eq(version))
                    .execute(connection)
                    .map_err(db_error)
            })?;
            if deleted == 0 {
                return Err(concurrent_update("Reservation", id));
            }
            lock(&self.reservation_versions).remove(&id);
        }
        self.collect_from(reservation);
        Ok(())
    }
}

fn concurrent_update(aggregate: &'static str, id: impl ToString) -> DomainError {
    DomainError::ConcurrentUpdate {
        aggregate,
        id: id.to_string(),
    }
}

impl UnitOfWork for DieselReservationUnitOfWork {
    fn next_event(&self) -> Option<Box<dyn DomainEvent>> {
        lock(&self.events).pop_front()
    }

    fn commit(&self) -> Result<(), DomainError> {
        self.transaction.commit()
    }
}

impl ReservationUnitOfWork for DieselReservationUnitOfWork {
    fn stock_items(&self) -> &dyn StockItemRepository {
        self
    }

    fn reservations(&self) -> &dyn StockReservationRepository {
        self
    }

    fn synchronizations(&self) -> &dyn TransactionSynchronizations {
        &*self.transaction
    }
}

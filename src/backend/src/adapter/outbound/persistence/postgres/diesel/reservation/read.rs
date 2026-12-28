use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::adapter::outbound::persistence::postgres::diesel::schema::{
    stock_item, stock_reservation,
};
use crate::adapter::outbound::persistence::postgres::diesel::{ConnectionSource, PgPool, db_error};
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::reservation::port::ReservationReadRepository;
use crate::application::reservation::view::{ReservationView, StockItemView};
use crate::domain::exception::DomainError;

diesel::define_sql_function!(fn lower(value: diesel::sql_types::Text) -> diesel::sql_types::Text);

/// Lato lettura: proiezioni direttamente nelle view, senza aggregati.
pub struct DieselReservationReadRepository(ConnectionSource);

impl DieselReservationReadRepository {
    pub fn new(pool: PgPool) -> Self {
        Self(ConnectionSource::Pool(pool))
    }
}

type ReservationColumns = (
    stock_reservation::id,
    stock_reservation::sku,
    stock_item::product_name,
    stock_reservation::customer_code,
    stock_reservation::quantity,
    stock_reservation::note,
    stock_reservation::created_at,
    stock_reservation::updated_at,
);

type StockItemColumns = (
    stock_item::sku,
    stock_item::product_name,
    stock_item::on_hand,
    stock_item::allocated,
    stock_item::created_at,
    stock_item::updated_at,
);

type ReservationTuple = (
    Uuid,
    String,
    String,
    String,
    i32,
    Option<String>,
    DateTime<Utc>,
    DateTime<Utc>,
);

type StockItemTuple = (String, String, i32, i32, DateTime<Utc>, DateTime<Utc>);

fn to_reservation(row: ReservationTuple) -> ReservationView {
    let (id, sku, product_name, customer_code, quantity, note, created_at, updated_at) = row;
    ReservationView {
        id,
        sku,
        product_name,
        customer_code,
        quantity,
        note,
        created_at,
        updated_at,
    }
}

fn to_stock_item(row: StockItemTuple) -> StockItemView {
    let (sku, product_name, on_hand, allocated, created_at, updated_at) = row;
    StockItemView {
        sku,
        product_name,
        on_hand,
        allocated,
        created_at,
        updated_at,
    }
}

/// "_" e' ammesso negli SKU: senza escape in LIKE varrebbe come carattere jolly.
fn contains(value: &str) -> String {
    let escaped = value
        .to_lowercase()
        .replace('!', "!!")
        .replace('%', "!%")
        .replace('_', "!_");
    format!("%{escaped}%")
}

/// Filtro sulla sola tabella delle prenotazioni, valido sia per la pagina sia per il conteggio.
macro_rules! filter_reservations {
    ($query:expr, $sku:expr, $customer_code:expr) => {{
        let mut query = $query;
        if let Some(sku) = $sku {
            query = query.filter(
                lower(stock_reservation::sku)
                    .like(contains(sku))
                    .escape('!'),
            );
        }
        if let Some(customer_code) = $customer_code {
            query = query.filter(
                lower(stock_reservation::customer_code)
                    .like(contains(customer_code))
                    .escape('!'),
            );
        }
        query
    }};
}

/// Whitelist campo logico -> colonna, evita injection nell'ORDER BY.
macro_rules! order_reservations {
    ($query:expr, $page:expr) => {{
        macro_rules! by {
            ($column:expr) => {
                match $page.direction() {
                    SortDirection::Asc => $query.order($column.asc()),
                    SortDirection::Desc => $query.order($column.desc()),
                }
            };
        }
        match $page.sort_by() {
            Some("sku") => by!(stock_reservation::sku),
            Some("customerCode") => by!(stock_reservation::customer_code),
            Some("quantity") => by!(stock_reservation::quantity),
            _ => by!(stock_reservation::created_at),
        }
    }};
}

impl ReservationReadRepository for DieselReservationReadRepository {
    fn find_reservation(&self, id: Uuid) -> Result<Option<ReservationView>, DomainError> {
        self.0.with(|connection| {
            stock_reservation::table
                .inner_join(stock_item::table)
                .filter(stock_reservation::id.eq(id))
                .select(ReservationColumns::default())
                .first(connection)
                .optional()
                .map(|row| row.map(to_reservation))
                .map_err(db_error)
        })
    }

    fn search_reservations(
        &self,
        sku: Option<&str>,
        customer_code: Option<&str>,
        page: &PageRequest,
    ) -> Result<PageResult<ReservationView>, DomainError> {
        self.0.with(|connection| {
            let joined = stock_reservation::table.inner_join(stock_item::table);
            let filtered = filter_reservations!(joined.into_boxed(), sku, customer_code);
            let rows = order_reservations!(filtered, page)
                // "id" come secondo criterio rende la paginazione deterministica
                .then_order_by(stock_reservation::id.asc())
                .offset(page.offset())
                .limit(page.size().into())
                .select(ReservationColumns::default())
                .load(connection)
                .map_err(db_error)?;
            let total =
                filter_reservations!(stock_reservation::table.into_boxed(), sku, customer_code)
                    .count()
                    .get_result(connection)
                    .map_err(db_error)?;
            let content = rows.into_iter().map(to_reservation).collect();
            Ok(PageResult::new(content, total, page.page(), page.size()))
        })
    }

    fn find_stock_item(&self, sku: &str) -> Result<Option<StockItemView>, DomainError> {
        self.0.with(|connection| {
            stock_item::table
                .find(sku)
                .select(StockItemColumns::default())
                .first(connection)
                .optional()
                .map(|row| row.map(to_stock_item))
                .map_err(db_error)
        })
    }

    fn search_stock_items(
        &self,
        sku: Option<&str>,
        page: &PageRequest,
    ) -> Result<PageResult<StockItemView>, DomainError> {
        // Senza filtro "%%" seleziona tutto: lo SKU non e' mai nullo
        let pattern = contains(sku.unwrap_or_default());
        let filter = || lower(stock_item::sku).like(pattern.clone()).escape('!');
        self.0.with(|connection| {
            let rows = stock_item::table
                .filter(filter())
                .order(stock_item::sku.asc())
                .offset(page.offset())
                .limit(page.size().into())
                .select(StockItemColumns::default())
                .load(connection)
                .map_err(db_error)?;
            let total = stock_item::table
                .filter(filter())
                .count()
                .get_result(connection)
                .map_err(db_error)?;
            let content = rows.into_iter().map(to_stock_item).collect();
            Ok(PageResult::new(content, total, page.page(), page.size()))
        })
    }
}

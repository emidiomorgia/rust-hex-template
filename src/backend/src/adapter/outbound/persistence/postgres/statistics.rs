//! Query aggregata delle statistiche di categoria e conversione della riga, condivise dai due stack.

use bigdecimal::{BigDecimal, RoundingMode};
use diesel::QueryableByName;
use diesel::sql_types::{BigInt, Nullable, Numeric};

use crate::application::port::outbound::CategoryStatistics;

pub const STATISTICS_SQL: &str = "\
    SELECT count(*) AS product_count, \
           sum(CASE WHEN active THEN 1 ELSE 0 END) AS active_count, \
           avg(price) AS average_price, \
           min(price) AS min_price, \
           max(price) AS max_price, \
           sum(stock) AS total_stock \
    FROM product \
    WHERE lower(category) = $1";

/// Con zero righe gli aggregati, tranne il conteggio, sono null.
#[derive(Debug, Default, QueryableByName, sqlx::FromRow)]
pub struct StatisticsRow {
    #[diesel(sql_type = BigInt)]
    pub product_count: i64,
    #[diesel(sql_type = Nullable<BigInt>)]
    pub active_count: Option<i64>,
    #[diesel(sql_type = Nullable<Numeric>)]
    pub average_price: Option<BigDecimal>,
    #[diesel(sql_type = Nullable<Numeric>)]
    pub min_price: Option<BigDecimal>,
    #[diesel(sql_type = Nullable<Numeric>)]
    pub max_price: Option<BigDecimal>,
    #[diesel(sql_type = Nullable<BigInt>)]
    pub total_stock: Option<i64>,
}

pub fn category_param(category: &str) -> String {
    category.to_lowercase()
}

impl From<StatisticsRow> for CategoryStatistics {
    fn from(row: StatisticsRow) -> Self {
        if row.product_count == 0 {
            return Self::empty();
        }
        let price =
            |value: Option<BigDecimal>| value.map(|v| v.with_scale_round(2, RoundingMode::HalfUp));
        Self {
            product_count: row.product_count,
            active_count: row.active_count.unwrap_or(0),
            average_price: price(row.average_price),
            min_price: price(row.min_price),
            max_price: price(row.max_price),
            total_stock: row.total_stock.unwrap_or(0),
        }
    }
}

use diesel::prelude::*;
use diesel::sql_types::Text;

use super::{ConnectionSource, db_error};
use crate::adapter::outbound::persistence::postgres::statistics::{
    STATISTICS_SQL, StatisticsRow, category_param,
};
use crate::application::port::outbound::{CategoryStatistics, CategoryStatisticsReader};
use crate::domain::exception::DomainError;

/// Statistiche di categoria con una sola query aggregata.
///
/// Il metodo gira su un thread del `db-executor`, non su quello della richiesta: con `ConnectionSource::Pool`
/// usa una connessione propria, senza dipendere dal contesto del chiamante.
pub struct DieselCategoryStatisticsReader(pub ConnectionSource);

fn statistics_query(
    category: &str,
) -> diesel::query_builder::BoxedSqlQuery<'static, diesel::pg::Pg, diesel::query_builder::SqlQuery>
{
    diesel::sql_query(STATISTICS_SQL)
        .into_boxed()
        .bind::<Text, _>(category_param(category))
}

impl CategoryStatisticsReader for DieselCategoryStatisticsReader {
    fn statistics_for(&self, category: &str) -> Result<CategoryStatistics, DomainError> {
        self.0.with(|connection| {
            statistics_query(category)
                .get_result::<StatisticsRow>(connection)
                .map(Into::into)
                .map_err(db_error)
        })
    }
}

/// Porting di `CategoryStatisticsPersistenceAdapterUnitTest`: al posto dell'EntityManager mock si verificano
/// parametro della query e conversione della riga.
#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;

    use super::*;

    fn price(value: &str) -> Option<BigDecimal> {
        Some(value.parse().unwrap())
    }

    #[test]
    fn queries_with_lowercase_category_and_converts_aggregates() {
        let query = statistics_query("Peripherals");
        let sql = diesel::debug_query::<diesel::pg::Pg, _>(&query).to_string();
        assert!(sql.contains("lower(category) = $1"), "{sql}");
        assert!(sql.ends_with(r#"-- binds: ["peripherals"]"#), "{sql}");

        let stats = CategoryStatistics::from(StatisticsRow {
            product_count: 3,
            active_count: Some(2),
            average_price: price("19.966666"),
            min_price: price("9.90"),
            max_price: price("30.00"),
            total_stock: Some(17),
        });
        assert_eq!(stats.product_count, 3);
        assert_eq!(stats.active_count, 2);
        assert_eq!(stats.average_price, price("19.97"));
        assert_eq!(stats.min_price, price("9.90"));
        assert_eq!(stats.max_price, price("30.00"));
        assert_eq!(stats.total_stock, 17);
    }

    /// In Java gli aggregati arrivano come `Integer` o `Double`; qui i tipi sono fissi e resta la scala.
    #[test]
    fn accepts_integer_sums() {
        let stats = CategoryStatistics::from(StatisticsRow {
            product_count: 1,
            active_count: Some(1),
            average_price: price("5.0"),
            min_price: price("5.00"),
            max_price: price("5.00"),
            total_stock: Some(4),
        });
        assert_eq!(stats.active_count, 1);
        assert_eq!(stats.average_price.unwrap().to_plain_string(), "5.00");
        assert_eq!(stats.total_stock, 4);
    }

    #[test]
    fn empty_category_returns_empty_statistics() {
        let stats = CategoryStatistics::from(StatisticsRow::default());
        assert_eq!(stats, CategoryStatistics::empty());
    }
}

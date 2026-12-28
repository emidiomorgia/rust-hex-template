//! Porting di `CategoryStatisticsPersistenceAdapterTest` e della versione reattiva: aggregati su PostgreSQL reale,
//! case-insensitive e categoria vuota. Isolamento con categoria univoca.

use catalog::adapter::outbound::persistence::postgres::diesel::product::DieselProductRepository;
use catalog::adapter::outbound::persistence::postgres::diesel::statistics::DieselCategoryStatisticsReader;
use catalog::adapter::outbound::persistence::postgres::diesel::{
    ConnectionSource, DieselTransaction,
};
use catalog::adapter::outbound::persistence::postgres::sqlx::statistics::SqlxCategoryStatisticsReader;
use catalog::application::port::outbound::reactive::ReactiveCategoryStatisticsReader;
use catalog::application::port::outbound::{
    CategoryStatistics, CategoryStatisticsReader, ProductRepository,
};
use catalog::domain::model::Product;

use crate::support::{diesel_pool, sqlx_pool, unique};

fn save(source: &ConnectionSource, category: &str, price: &str, stock: i32, active: bool) {
    let t0 = "2026-01-01T10:00:00Z".parse().unwrap();
    let product = Product {
        id: None,
        sku: unique("SKU"),
        name: "p".into(),
        description: None,
        category: category.into(),
        price: price.parse().unwrap(),
        stock,
        active,
        created_at: t0,
        updated_at: t0,
    };
    let repository = DieselProductRepository::new(source.clone());
    repository.save(&product).unwrap();
}

fn save_three(source: &ConnectionSource, category: &str) {
    save(source, category, "10.00", 5, true);
    save(source, category, "20.00", 7, true);
    save(source, category, "30.05", 0, false);
}

fn assert_three(stats: &CategoryStatistics) {
    let price = |value: &str| Some(value.parse().unwrap());
    assert_eq!(stats.product_count, 3);
    assert_eq!(stats.active_count, 2);
    assert_eq!(stats.average_price, price("20.02"));
    assert_eq!(stats.min_price, price("10.00"));
    assert_eq!(stats.max_price, price("30.05"));
    assert_eq!(stats.total_stock, 12);
}

mod blocking {
    use super::*;

    /// Transazione annullata a fine test.
    fn source() -> ConnectionSource {
        ConnectionSource::Transaction(DieselTransaction::begin(&diesel_pool()).unwrap())
    }

    fn statistics_for(source: &ConnectionSource, category: &str) -> CategoryStatistics {
        let adapter = DieselCategoryStatisticsReader(source.clone());
        adapter.statistics_for(category).unwrap()
    }

    #[test]
    fn computes_aggregates_of_the_category() {
        let (source, category) = (source(), unique("Cat"));
        save_three(&source, &category);
        assert_three(&statistics_for(&source, &category));
    }

    #[test]
    fn category_match_is_case_insensitive() {
        let (source, category) = (source(), unique("Cat"));
        save(&source, &category, "10.00", 1, true);
        let stats = statistics_for(&source, &category.to_uppercase());
        assert_eq!(stats.product_count, 1);
    }

    #[test]
    fn empty_category_returns_empty_statistics() {
        let stats = statistics_for(&source(), &unique("Cat"));
        assert_eq!(stats, CategoryStatistics::empty());
    }
}

mod reactive {
    use super::*;

    /// Dati confermati, come nell'originale: li legge un'altra connessione.
    async fn prepare(work: impl FnOnce(&ConnectionSource) + Send + 'static) {
        let insert = move || work(&ConnectionSource::Pool(diesel_pool()));
        tokio::task::spawn_blocking(insert).await.unwrap();
    }

    async fn statistics_for(category: &str) -> CategoryStatistics {
        let adapter = SqlxCategoryStatisticsReader(sqlx_pool().await);
        adapter.statistics_for(category).await.unwrap()
    }

    #[tokio::test]
    async fn computes_aggregates_of_the_category() {
        let category = unique("RCat");
        let saved = category.clone();
        prepare(move |source| save_three(source, &saved)).await;
        assert_three(&statistics_for(&category).await);
    }

    #[tokio::test]
    async fn category_match_is_case_insensitive() {
        let category = unique("RCat");
        let saved = category.clone();
        prepare(move |source| save(source, &saved, "10.00", 1, true)).await;
        assert_eq!(
            statistics_for(&category.to_uppercase()).await.product_count,
            1
        );
    }

    #[tokio::test]
    async fn empty_category_returns_empty_statistics() {
        assert_eq!(
            statistics_for(&unique("RCat")).await,
            CategoryStatistics::empty()
        );
    }
}

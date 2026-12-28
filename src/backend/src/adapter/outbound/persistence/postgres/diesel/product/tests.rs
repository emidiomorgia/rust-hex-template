//! Porting di `ProductPersistenceAdapterUnitTest`: SQL, parametri e mappatura, senza database.
//! I casi che richiedono il database sono in `tests/database/product_persistence_adapter.rs`.

use chrono::{DateTime, Utc};
use diesel::pg::Pg;

use super::*;
use crate::application::pagination::SortDirection;

fn t0() -> DateTime<Utc> {
    "2026-01-01T10:00:00Z".parse().unwrap()
}

fn row(id: i64, sku: &str, name: &str) -> ProductRow {
    ProductRow {
        id,
        sku: sku.into(),
        name: name.into(),
        description: Some(format!("desc {name}")),
        category: "peripherals".into(),
        price: "19.90".parse().unwrap(),
        stock: 7,
        active: true,
        created_at: t0(),
        updated_at: t0(),
    }
}

mod search {
    use bigdecimal::BigDecimal;

    use super::*;

    fn page(sort_by: &str, direction: SortDirection) -> PageRequest {
        PageRequest::new(0, 20, Some(sort_by.into()), direction).unwrap()
    }

    fn first_page() -> PageRequest {
        page("name", SortDirection::Asc)
    }

    fn sql(criteria: &ProductSearchCriteria, page: &PageRequest) -> String {
        diesel::debug_query::<Pg, _>(&page_query(criteria, page)).to_string()
    }

    fn assert_order(sql: &str, order: &str) {
        assert!(sql.contains(&format!(" ORDER BY {order} LIMIT ")), "{sql}");
    }

    #[test]
    fn without_criteria_uses_find_all() {
        let sql = sql(&ProductSearchCriteria::default(), &first_page());

        assert!(!sql.contains("WHERE"), "{sql}");
        assert_order(&sql, "\"product\".\"name\" ASC, \"product\".\"id\" ASC");
    }

    #[test]
    fn all_criteria_build_hql_conditions_and_parameters() {
        let criteria = ProductSearchCriteria {
            name: Some("MoUsE".into()),
            category: Some("PERIPHERALS".into()),
            min_price: Some(BigDecimal::from(10)),
            max_price: Some(BigDecimal::from(40)),
            active: Some(true),
        };

        let sql = sql(&criteria, &first_page());

        assert!(
            sql.contains(
                " WHERE (((((lower(\"product\".\"name\") LIKE $1) \
                 AND (lower(\"product\".\"category\") = $2)) AND (\"product\".\"price\" >= $3)) \
                 AND (\"product\".\"price\" <= $4)) AND (\"product\".\"active\" = $5)) ORDER BY "
            ),
            "{sql}"
        );
        let binds = format!(
            "-- binds: [\"%mouse%\", \"peripherals\", {:?}, {:?}, true, 20, 0]",
            BigDecimal::from(10),
            BigDecimal::from(40)
        );
        assert!(sql.ends_with(&binds), "{sql}");
    }

    #[test]
    fn single_criterion_produces_single_condition() {
        let criteria = ProductSearchCriteria {
            active: Some(false),
            ..Default::default()
        };

        let sql = sql(&criteria, &first_page());

        assert!(
            sql.contains(" WHERE (\"product\".\"active\" = $1) ORDER BY "),
            "{sql}"
        );
        assert!(sql.ends_with("-- binds: [false, 20, 0]"), "{sql}");
    }

    #[test]
    fn desc_direction_on_whitelisted_field() {
        let sql = sql(
            &ProductSearchCriteria::default(),
            &page("price", SortDirection::Desc),
        );

        assert_order(&sql, "\"product\".\"price\" DESC, \"product\".\"id\" ASC");
    }

    #[test]
    fn unknown_sort_field_falls_back_to_id() {
        let sql = sql(
            &ProductSearchCriteria::default(),
            &page("description; drop table product", SortDirection::Asc),
        );

        assert_order(&sql, "\"product\".\"id\" ASC, \"product\".\"id\" ASC");
        assert!(!sql.contains("drop table"), "{sql}");
    }

    #[test]
    fn applies_page_and_maps_rows_with_total() {
        let request = PageRequest::new(2, 10, Some("name".into()), SortDirection::Asc).unwrap();

        let sql = sql(&ProductSearchCriteria::default(), &request);
        let rows = vec![row(1, "A-1", "Mouse"), row(2, "A-2", "Tastiera")];
        let page = to_page(rows, 42, &request);

        assert!(
            sql.ends_with("LIMIT $1 OFFSET $2 -- binds: [10, 20]"),
            "{sql}"
        );
        assert_eq!(page.total_elements, 42);
        assert_eq!(page.total_pages(), 5);
        assert_eq!(page.page, 2);
        let skus: Vec<_> = page.content.iter().map(|p| p.sku.as_str()).collect();
        assert_eq!(skus, ["A-1", "A-2"]);
        assert_eq!(page.content[0].created_at, t0());
    }
}

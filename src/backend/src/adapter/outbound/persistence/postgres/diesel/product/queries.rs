//! Filtro e ordinamento dei prodotti (`ProductQueries`). Whitelist e pattern sono usati anche
//! dall'adapter reattivo.

use diesel::dsl::Select;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::Text;

use super::row::ProductRow;
use crate::adapter::outbound::persistence::postgres::diesel::schema::product;
use crate::application::pagination::{PageRequest, SortDirection};
use crate::application::port::outbound::ProductSearchCriteria;

diesel::define_sql_function!(fn lower(value: Text) -> Text);

/// Colonne ordinabili: tutto cio' che non e' in whitelist diventa `Id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Id,
    Name,
    Price,
    Sku,
    CreatedAt,
}

impl SortColumn {
    /// Dal campo logico della richiesta.
    pub fn from_field(field: Option<&str>) -> Self {
        match field {
            Some("name") => Self::Name,
            Some("price") => Self::Price,
            Some("sku") => Self::Sku,
            Some("createdAt") => Self::CreatedAt,
            _ => Self::Id,
        }
    }

    /// Nome della colonna, sicuro da inserire in una query.
    pub fn column_name(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Name => "name",
            Self::Price => "price",
            Self::Sku => "sku",
            Self::CreatedAt => "created_at",
        }
    }
}

/// Pattern "contiene" per `lower(name) LIKE`. `%` e `_` restano jolly; il backslash e' un carattere
/// normale, come con Hibernate.
pub fn name_pattern(name: &str) -> String {
    format!("%{}%", name.to_lowercase().replace('\\', "\\\\"))
}

pub(super) type ProductQuery<'a> =
    product::BoxedQuery<'a, Pg, diesel::dsl::SqlTypeOf<diesel::dsl::AsSelect<ProductRow, Pg>>>;

type Selection = Select<product::table, diesel::dsl::AsSelect<ProductRow, Pg>>;

/// Righe che soddisfano tutti i criteri, senza ordinamento.
pub(super) fn filtered<'a>(criteria: &ProductSearchCriteria) -> ProductQuery<'a> {
    let selection: Selection = product::table.select(ProductRow::as_select());
    let mut query = selection.into_boxed();
    if let Some(name) = &criteria.name {
        query = query.filter(lower(product::name).like(name_pattern(name)));
    }
    if let Some(category) = &criteria.category {
        query = query.filter(lower(product::category).eq(category.to_lowercase()));
    }
    if let Some(min_price) = &criteria.min_price {
        query = query.filter(product::price.ge(min_price.clone()));
    }
    if let Some(max_price) = &criteria.max_price {
        query = query.filter(product::price.le(max_price.clone()));
    }
    if let Some(active) = criteria.active {
        query = query.filter(product::active.eq(active));
    }
    query
}

/// Ordinamento richiesto, con `id` come secondo criterio per una paginazione deterministica.
pub(super) fn sorted<'a>(query: ProductQuery<'a>, page: &PageRequest) -> ProductQuery<'a> {
    macro_rules! by {
        ($column:expr) => {
            match page.direction() {
                SortDirection::Asc => query.order_by($column.asc()),
                SortDirection::Desc => query.order_by($column.desc()),
            }
        };
    }
    let query = match SortColumn::from_field(page.sort_by()) {
        SortColumn::Id => by!(product::id),
        SortColumn::Name => by!(product::name),
        SortColumn::Price => by!(product::price),
        SortColumn::Sku => by!(product::sku),
        SortColumn::CreatedAt => by!(product::created_at),
    };
    query.then_order_by(product::id.asc())
}

#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;

    use super::*;

    fn sql(query: ProductQuery<'_>) -> String {
        diesel::debug_query::<Pg, _>(&query).to_string()
    }

    fn order_of(sort_by: Option<&str>, direction: SortDirection) -> String {
        let page = PageRequest::new(0, 10, sort_by.map(Into::into), direction).unwrap();
        let sql = sql(sorted(filtered(&ProductSearchCriteria::default()), &page));
        let (_, order) = sql.split_once(" ORDER BY ").unwrap();
        order.split_once(" -- binds").unwrap().0.to_owned()
    }

    #[test]
    fn no_criteria_gives_empty_where() {
        let sql = sql(filtered(&ProductSearchCriteria::default()));

        assert!(!sql.contains("WHERE"), "{sql}");
        assert!(sql.ends_with("-- binds: []"), "{sql}");
    }

    #[test]
    fn all_criteria_in_and_with_lowercase_text() {
        let sql = sql(filtered(&ProductSearchCriteria {
            name: Some("MoUse".into()),
            category: Some("PERIPHERALS".into()),
            min_price: Some(BigDecimal::from(1)),
            max_price: Some(BigDecimal::from(10)),
            active: Some(true),
        }));

        let (_, condition) = sql.split_once(" WHERE ").unwrap();
        let expected = format!(
            "(((((lower(\"product\".\"name\") LIKE $1) AND (lower(\"product\".\"category\") = $2)) \
             AND (\"product\".\"price\" >= $3)) AND (\"product\".\"price\" <= $4)) \
             AND (\"product\".\"active\" = $5)) -- binds: [\"%mouse%\", \"peripherals\", {:?}, {:?}, true]",
            BigDecimal::from(1),
            BigDecimal::from(10)
        );
        assert_eq!(condition, expected);
    }

    #[test]
    fn sort_uses_whitelist_and_id_as_tiebreaker() {
        assert_eq!(
            order_of(Some("price"), SortDirection::Desc),
            "\"product\".\"price\" DESC, \"product\".\"id\" ASC"
        );
    }

    #[test]
    fn missing_sort_field_falls_back_to_id() {
        assert!(order_of(None, SortDirection::Asc).starts_with("\"product\".\"id\" ASC"));
    }

    #[test]
    fn unknown_sort_field_falls_back_to_id() {
        assert!(
            order_of(Some("drop table"), SortDirection::Asc).starts_with("\"product\".\"id\" ASC")
        );
    }
}

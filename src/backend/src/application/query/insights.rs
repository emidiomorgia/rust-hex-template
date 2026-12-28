/// Statistiche e simulazione di una categoria.
#[derive(Debug, Clone, PartialEq)]
pub struct GetCategoryInsightsQuery {
    pub category: String,
    pub simulations: i32,
}

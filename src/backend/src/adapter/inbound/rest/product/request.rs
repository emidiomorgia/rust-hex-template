//! Request dei prodotti e relativi vincoli. I campi obbligatori sono `Option` per poter segnalare
//! tutte le violazioni insieme.

use bigdecimal::BigDecimal;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::adapter::decimal;
use crate::adapter::inbound::rest::extract::java_boolean;
use crate::adapter::validation::{Validate, Validator};

/// Dati per la creazione di un prodotto
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    /// Codice articolo univoco
    #[schema(max_length = 64, pattern = "^[A-Za-z0-9_-]+$", required = true, value_type = String, example = "SKU-0001")]
    pub sku: Option<String>,
    /// Nome del prodotto
    #[schema(max_length = 200, required = true, value_type = String, example = "Tastiera meccanica")]
    pub name: Option<String>,
    /// Descrizione estesa
    #[schema(max_length = 2000, example = "Layout ITA, switch rossi")]
    pub description: Option<String>,
    /// Categoria
    #[schema(max_length = 100, required = true, value_type = String, example = "peripherals")]
    pub category: Option<String>,
    /// Prezzo unitario
    #[serde(default, with = "decimal::option")]
    #[schema(minimum = 0, required = true, value_type = f64, example = 89.90)]
    pub price: Option<BigDecimal>,
    /// Quantita' disponibile
    #[schema(minimum = 0, required = true, value_type = i32, example = 25)]
    pub stock: Option<i32>,
    /// Prodotto vendibile
    #[schema(required = true, value_type = bool, example = true)]
    pub active: Option<bool>,
}

/// Sostituzione completa (PUT): tutti i campi obbligatori
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceProductRequest {
    #[schema(max_length = 64, pattern = "^[A-Za-z0-9_-]+$", required = true, value_type = String, example = "SKU-0001")]
    pub sku: Option<String>,
    #[schema(max_length = 200, required = true, value_type = String, example = "Tastiera meccanica v2")]
    pub name: Option<String>,
    #[schema(max_length = 2000, example = "Layout ITA, switch marroni")]
    pub description: Option<String>,
    #[schema(max_length = 100, required = true, value_type = String, example = "peripherals")]
    pub category: Option<String>,
    #[serde(default, with = "decimal::option")]
    #[schema(minimum = 0, required = true, value_type = f64, example = 99.90)]
    pub price: Option<BigDecimal>,
    #[schema(minimum = 0, required = true, value_type = i32, example = 10)]
    pub stock: Option<i32>,
    #[schema(required = true, value_type = bool, example = true)]
    pub active: Option<bool>,
}

/// Aggiornamento parziale: solo i campi valorizzati vengono modificati
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PatchProductRequest {
    #[schema(
        min_length = 1,
        max_length = 64,
        pattern = "^[A-Za-z0-9_-]+$",
        example = "SKU-0001-B"
    )]
    pub sku: Option<String>,
    #[schema(min_length = 1, max_length = 200, example = "Tastiera meccanica")]
    pub name: Option<String>,
    #[schema(max_length = 2000)]
    pub description: Option<String>,
    #[schema(min_length = 1, max_length = 100)]
    pub category: Option<String>,
    #[serde(default, with = "decimal::option")]
    #[schema(minimum = 0, value_type = Option<f64>, example = 79.90)]
    pub price: Option<BigDecimal>,
    #[schema(minimum = 0, example = 5)]
    pub stock: Option<i32>,
    #[schema(example = false)]
    pub active: Option<bool>,
}

/// Querystring della ricerca.
#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct SearchProductsRequest {
    /// Contenuto nel nome (case-insensitive)
    #[param(example = "tast")]
    pub name: Option<String>,
    /// Categoria (match esatto, case-insensitive)
    #[param(example = "peripherals")]
    pub category: Option<String>,
    /// Prezzo minimo incluso
    #[serde(default, deserialize_with = "decimal::query::deserialize")]
    #[param(value_type = Option<f64>, example = 10.00)]
    pub min_price: Option<BigDecimal>,
    /// Prezzo massimo incluso
    #[serde(default, deserialize_with = "decimal::query::deserialize")]
    #[param(value_type = Option<f64>, example = 100.00)]
    pub max_price: Option<BigDecimal>,
    /// Filtra per stato attivo
    #[serde(default, deserialize_with = "java_boolean")]
    #[param(example = true)]
    pub active: Option<bool>,
    /// Indice pagina, 0-based
    #[param(required = false, default = 0, minimum = 0, example = 0)]
    #[serde(default = "default_page")]
    pub page: i32,
    /// Elementi per pagina (1-100)
    #[param(
        required = false,
        default = 20,
        minimum = 1,
        maximum = 100,
        example = 20
    )]
    #[serde(default = "default_size")]
    pub size: i32,
    /// Campo di ordinamento: name, price, sku, createdAt
    #[param(
        required = false,
        default = "name",
        pattern = "name|price|sku|createdAt",
        example = "price"
    )]
    #[serde(default = "default_sort")]
    pub sort: String,
    /// Direzione: asc | desc
    #[param(
        required = false,
        default = "asc",
        pattern = "(?i)asc|desc",
        example = "desc"
    )]
    #[serde(default = "default_direction")]
    pub direction: String,
}

impl Default for SearchProductsRequest {
    fn default() -> Self {
        Self {
            name: None,
            category: None,
            min_price: None,
            max_price: None,
            active: None,
            page: default_page(),
            size: default_size(),
            sort: default_sort(),
            direction: default_direction(),
        }
    }
}

fn default_page() -> i32 {
    0
}

fn default_size() -> i32 {
    20
}

fn default_sort() -> String {
    "name".into()
}

fn default_direction() -> String {
    "asc".into()
}

/// Vincoli comuni a creazione e sostituzione.
struct FullProduct<'a> {
    sku: &'a Option<String>,
    name: &'a Option<String>,
    description: &'a Option<String>,
    category: &'a Option<String>,
    price: &'a Option<BigDecimal>,
    stock: &'a Option<i32>,
    active: &'a Option<bool>,
}

impl Validate for FullProduct<'_> {
    fn validate(&self, v: &mut Validator) {
        v.not_blank("sku", self.sku.as_deref())
            .size("sku", self.sku.as_deref(), 0, 64)
            .code("sku", self.sku.as_deref())
            .not_blank("name", self.name.as_deref())
            .size("name", self.name.as_deref(), 0, 200)
            .size("description", self.description.as_deref(), 0, 2000)
            .not_blank("category", self.category.as_deref())
            .size("category", self.category.as_deref(), 0, 100)
            .not_null("price", self.price)
            .decimal_not_negative("price", self.price.as_ref())
            .digits("price", self.price.as_ref(), 10, 2)
            .not_null("stock", self.stock)
            .positive_or_zero("stock", self.stock.map(i64::from))
            .not_null("active", self.active);
    }
}

impl Validate for CreateProductRequest {
    fn validate(&self, validator: &mut Validator) {
        FullProduct {
            sku: &self.sku,
            name: &self.name,
            description: &self.description,
            category: &self.category,
            price: &self.price,
            stock: &self.stock,
            active: &self.active,
        }
        .validate(validator);
    }
}

impl Validate for ReplaceProductRequest {
    fn validate(&self, validator: &mut Validator) {
        FullProduct {
            sku: &self.sku,
            name: &self.name,
            description: &self.description,
            category: &self.category,
            price: &self.price,
            stock: &self.stock,
            active: &self.active,
        }
        .validate(validator);
    }
}

impl Validate for PatchProductRequest {
    fn validate(&self, v: &mut Validator) {
        v.size("sku", self.sku.as_deref(), 1, 64)
            .code("sku", self.sku.as_deref())
            .size("name", self.name.as_deref(), 1, 200)
            .size("description", self.description.as_deref(), 0, 2000)
            .size("category", self.category.as_deref(), 1, 100)
            .decimal_not_negative("price", self.price.as_ref())
            .digits("price", self.price.as_ref(), 10, 2)
            .positive_or_zero("stock", self.stock.map(i64::from));
    }
}

impl Validate for SearchProductsRequest {
    fn validate(&self, v: &mut Validator) {
        v.decimal_not_negative("minPrice", self.min_price.as_ref())
            .decimal_not_negative("maxPrice", self.max_price.as_ref())
            .min("page", Some(self.page.into()), 0)
            .min("size", Some(self.size.into()), 1)
            .max("size", Some(self.size.into()), 100)
            .one_of(
                "sort",
                Some(&self.sort),
                &["name", "price", "sku", "createdAt"],
            )
            .sort_direction("direction", Some(&self.direction));
    }
}

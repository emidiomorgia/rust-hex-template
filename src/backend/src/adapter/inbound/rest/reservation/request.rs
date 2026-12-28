use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::adapter::validation::{Validate, Validator};

const MAX_NOTE: usize = 500;

/// Dati per la creazione di una prenotazione
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlaceReservationRequest {
    /// SKU con una giacenza registrata
    #[schema(required = true, value_type = String, max_length = 64, pattern = "^[A-Za-z0-9_-]+$", example = "SKU-0001")]
    pub sku: Option<String>,
    /// Codice cliente
    #[schema(required = true, value_type = String, max_length = 64, pattern = "^[A-Za-z0-9_-]+$", example = "CUST-01")]
    pub customer_code: Option<String>,
    /// Quantita' da prenotare
    #[schema(required = true, value_type = i32, minimum = 1, example = 10)]
    pub quantity: Option<i32>,
    /// Nota libera
    #[schema(max_length = 500, example = "Ritiro in sede")]
    pub note: Option<String>,
}

/// Sostituisce i campi modificabili (PUT); SKU e cliente non cambiano dopo la creazione
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ChangeReservationRequest {
    #[schema(required = true, value_type = i32, minimum = 1, example = 15)]
    pub quantity: Option<i32>,
    /// Assente o null: la nota viene cancellata
    #[schema(max_length = 500)]
    pub note: Option<String>,
}

/// Aggiornamento parziale: solo i campi valorizzati cambiano
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct PatchReservationRequest {
    #[schema(minimum = 1, example = 5)]
    pub quantity: Option<i32>,
    #[schema(max_length = 500)]
    pub note: Option<String>,
}

/// Giacenza iniziale di uno SKU
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegisterStockItemRequest {
    #[schema(required = true, value_type = String, max_length = 64, pattern = "^[A-Za-z0-9_-]+$", example = "SKU-0001")]
    pub sku: Option<String>,
    #[schema(required = true, value_type = String, max_length = 200, example = "Tastiera meccanica")]
    pub product_name: Option<String>,
    /// Giacenza fisica
    #[schema(required = true, value_type = i32, minimum = 0, example = 100)]
    pub on_hand: Option<i32>,
}

/// Rettifica della giacenza fisica
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdjustStockRequest {
    /// Nuova giacenza fisica, non inferiore alla quantita' impegnata
    #[schema(required = true, value_type = i32, minimum = 0, example = 120)]
    pub on_hand: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(default, rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct SearchReservationsRequest {
    /// Contenuto nello SKU (case-insensitive)
    #[param(example = "SKU-0001")]
    pub sku: Option<String>,
    /// Contenuto nel codice cliente (case-insensitive)
    #[param(example = "CUST-01")]
    pub customer_code: Option<String>,
    #[param(default = 0, minimum = 0, maximum = 1_000_000)]
    pub page: i32,
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub size: i32,
    #[param(default = "createdAt", pattern = "createdAt|sku|customerCode|quantity")]
    pub sort: String,
    #[param(default = "desc", pattern = "(?i)asc|desc")]
    pub direction: String,
}

impl Default for SearchReservationsRequest {
    fn default() -> Self {
        Self {
            sku: None,
            customer_code: None,
            page: 0,
            size: 20,
            sort: "createdAt".into(),
            direction: "desc".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(default)]
#[into_params(parameter_in = Query)]
pub struct SearchStockItemsRequest {
    /// Contenuto nello SKU (case-insensitive)
    #[param(example = "SKU-0001")]
    pub sku: Option<String>,
    #[param(default = 0, minimum = 0, maximum = 1_000_000)]
    pub page: i32,
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub size: i32,
}

impl Default for SearchStockItemsRequest {
    fn default() -> Self {
        Self {
            sku: None,
            page: 0,
            size: 20,
        }
    }
}

fn validate_code(v: &mut Validator, field: &str, value: Option<&str>) {
    v.not_blank(field, value)
        .size(field, value, 0, 64)
        .code(field, value);
}

fn validate_paging(v: &mut Validator, page: i32, size: i32) {
    v.min("page", Some(page.into()), 0)
        .max("page", Some(page.into()), 1_000_000)
        .min("size", Some(size.into()), 1)
        .max("size", Some(size.into()), 100);
}

impl Validate for PlaceReservationRequest {
    fn validate(&self, v: &mut Validator) {
        validate_code(v, "sku", self.sku.as_deref());
        validate_code(v, "customerCode", self.customer_code.as_deref());
        v.not_null("quantity", &self.quantity)
            .positive("quantity", self.quantity.map(i64::from))
            .size("note", self.note.as_deref(), 0, MAX_NOTE);
    }
}

impl Validate for ChangeReservationRequest {
    fn validate(&self, v: &mut Validator) {
        v.not_null("quantity", &self.quantity)
            .positive("quantity", self.quantity.map(i64::from))
            .size("note", self.note.as_deref(), 0, MAX_NOTE);
    }
}

impl Validate for PatchReservationRequest {
    fn validate(&self, v: &mut Validator) {
        v.positive("quantity", self.quantity.map(i64::from)).size(
            "note",
            self.note.as_deref(),
            0,
            MAX_NOTE,
        );
    }
}

impl Validate for RegisterStockItemRequest {
    fn validate(&self, v: &mut Validator) {
        validate_code(v, "sku", self.sku.as_deref());
        v.not_blank("productName", self.product_name.as_deref())
            .size("productName", self.product_name.as_deref(), 0, 200)
            .not_null("onHand", &self.on_hand)
            .positive_or_zero("onHand", self.on_hand.map(i64::from));
    }
}

impl Validate for AdjustStockRequest {
    fn validate(&self, v: &mut Validator) {
        v.not_null("onHand", &self.on_hand)
            .positive_or_zero("onHand", self.on_hand.map(i64::from));
    }
}

impl Validate for SearchReservationsRequest {
    fn validate(&self, v: &mut Validator) {
        validate_paging(v, self.page, self.size);
        v.one_of(
            "sort",
            Some(&self.sort),
            &["createdAt", "sku", "customerCode", "quantity"],
        )
        .sort_direction("direction", Some(&self.direction));
    }
}

impl Validate for SearchStockItemsRequest {
    fn validate(&self, v: &mut Validator) {
        validate_paging(v, self.page, self.size);
    }
}

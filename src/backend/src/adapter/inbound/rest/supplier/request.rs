//! Request dei fornitori con i vincoli dell'originale. I campi obbligatori sono `Option`: l'assenza e'
//! una violazione, non un errore di lettura.

use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::adapter::inbound::rest::extract::java_boolean;
use crate::adapter::validation::{Validate, Validator};

const MAX_CATEGORIES: usize = 20;

/// Dati per la creazione di un fornitore
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct CreateSupplierRequest {
    /// Codice fornitore univoco
    #[schema(
        required = true,
        nullable = false,
        max_length = 32,
        pattern = "^[A-Za-z0-9_-]+$",
        example = "SUP-0001"
    )]
    pub code: Option<String>,
    /// Ragione sociale
    #[schema(
        required = true,
        nullable = false,
        max_length = 200,
        example = "Periferiche Srl"
    )]
    pub name: Option<String>,
    /// Email di contatto
    #[schema(
        required = true,
        nullable = false,
        max_length = 254,
        format = "email",
        example = "ordini@periferiche.it"
    )]
    pub email: Option<String>,
    /// Paese, codice ISO 3166-1 alpha-2
    #[schema(
        required = true,
        nullable = false,
        pattern = "^[A-Za-z]{2}$",
        example = "IT"
    )]
    pub country: Option<String>,
    /// Categorie merceologiche fornite
    #[schema(value_type = Option<Vec<String>>, max_items = 20, example = json!(["peripherals", "audio"]))]
    pub categories: Option<Vec<Option<String>>>,
    /// Fornitore attivo
    #[schema(required = true, nullable = false, example = true)]
    pub active: Option<bool>,
}

/// Sostituzione completa (PUT): categorie assenti = nessuna categoria
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct ReplaceSupplierRequest {
    #[schema(
        required = true,
        nullable = false,
        max_length = 32,
        pattern = "^[A-Za-z0-9_-]+$",
        example = "SUP-0001"
    )]
    pub code: Option<String>,
    #[schema(
        required = true,
        nullable = false,
        max_length = 200,
        example = "Periferiche Srl"
    )]
    pub name: Option<String>,
    #[schema(
        required = true,
        nullable = false,
        max_length = 254,
        format = "email",
        example = "ordini@periferiche.it"
    )]
    pub email: Option<String>,
    #[schema(
        required = true,
        nullable = false,
        pattern = "^[A-Za-z]{2}$",
        example = "IT"
    )]
    pub country: Option<String>,
    #[schema(value_type = Option<Vec<String>>, max_items = 20, example = json!(["peripherals"]))]
    pub categories: Option<Vec<Option<String>>>,
    #[schema(required = true, nullable = false, example = true)]
    pub active: Option<bool>,
}

/// Aggiornamento parziale: solo i campi valorizzati vengono modificati
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct PatchSupplierRequest {
    #[schema(
        min_length = 1,
        max_length = 32,
        pattern = "^[A-Za-z0-9_-]+$",
        example = "SUP-0001-B"
    )]
    pub code: Option<String>,
    #[schema(min_length = 1, max_length = 200, example = "Periferiche Spa")]
    pub name: Option<String>,
    #[schema(
        max_length = 254,
        format = "email",
        example = "acquisti@periferiche.it"
    )]
    pub email: Option<String>,
    #[schema(pattern = "^[A-Za-z]{2}$", example = "FR")]
    pub country: Option<String>,
    #[schema(value_type = Option<Vec<String>>, max_items = 20)]
    pub categories: Option<Vec<Option<String>>>,
    #[schema(example = false)]
    pub active: Option<bool>,
}

/// Parametri in querystring per la ricerca dei fornitori.
#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(default)]
#[into_params(parameter_in = Query)]
pub struct SearchSuppliersRequest {
    /// Contenuto nel nome (case-insensitive)
    #[param(example = "peri")]
    pub name: Option<String>,
    /// Paese, codice ISO a 2 lettere
    #[param(pattern = "^[A-Za-z]{2}$", example = "IT")]
    pub country: Option<String>,
    /// Categoria fornita (match esatto, case-insensitive)
    #[param(example = "audio")]
    pub category: Option<String>,
    /// Filtra per stato attivo
    #[serde(deserialize_with = "java_boolean")]
    #[param(example = true)]
    pub active: Option<bool>,
    /// Indice pagina, 0-based
    #[param(default = 0, minimum = 0, example = 0)]
    pub page: i32,
    /// Elementi per pagina (1-100)
    #[param(default = 20, minimum = 1, maximum = 100, example = 20)]
    pub size: i32,
    /// Campo di ordinamento: name, code, createdAt
    #[param(default = "name", pattern = "name|code|createdAt", example = "name")]
    pub sort: String,
    /// Direzione: asc | desc
    #[param(default = "asc", pattern = "(?i)asc|desc", example = "asc")]
    pub direction: String,
}

impl Default for SearchSuppliersRequest {
    fn default() -> Self {
        Self {
            name: None,
            country: None,
            category: None,
            active: None,
            page: 0,
            size: 20,
            sort: "name".into(),
            direction: "asc".into(),
        }
    }
}

/// Vincoli comuni a tutte le request di scrittura; i campi assenti li soddisfano.
fn validate_fields(
    validator: &mut Validator,
    min: usize,
    code: Option<&str>,
    name: Option<&str>,
    email: Option<&str>,
    country: Option<&str>,
    categories: Option<&[Option<String>]>,
) {
    validator.size("code", code, min, 32).code("code", code);
    validator.size("name", name, min, 200);
    validator.email("email", email).size("email", email, 0, 254);
    validator.country("country", country);
    validator.list_size("categories", categories, MAX_CATEGORIES);
    for (index, category) in categories.into_iter().flatten().enumerate() {
        // Stesso nome di campo di Hibernate Validator per gli elementi di una lista
        let field = format!("categories[{index}].<list element>");
        validator
            .not_blank(&field, category.as_deref())
            .size(&field, category.as_deref(), 0, 100);
    }
}

/// Vincoli di POST e PUT: tutti i campi tranne le categorie sono obbligatori.
macro_rules! validate_complete {
    ($request:ident) => {
        impl Validate for $request {
            fn validate(&self, validator: &mut Validator) {
                validator
                    .not_blank("code", self.code.as_deref())
                    .not_blank("name", self.name.as_deref())
                    .not_blank("email", self.email.as_deref())
                    .not_blank("country", self.country.as_deref())
                    .not_null("active", &self.active);
                validate_fields(
                    validator,
                    0,
                    self.code.as_deref(),
                    self.name.as_deref(),
                    self.email.as_deref(),
                    self.country.as_deref(),
                    self.categories.as_deref(),
                );
            }
        }
    };
}

validate_complete!(CreateSupplierRequest);
validate_complete!(ReplaceSupplierRequest);

impl Validate for PatchSupplierRequest {
    fn validate(&self, validator: &mut Validator) {
        validate_fields(
            validator,
            1,
            self.code.as_deref(),
            self.name.as_deref(),
            self.email.as_deref(),
            self.country.as_deref(),
            self.categories.as_deref(),
        );
    }
}

impl Validate for SearchSuppliersRequest {
    fn validate(&self, validator: &mut Validator) {
        validator
            .country("country", self.country.as_deref())
            .min("page", Some(self.page.into()), 0)
            .min("size", Some(self.size.into()), 1)
            .max("size", Some(self.size.into()), 100)
            .one_of("sort", Some(&self.sort), &["name", "code", "createdAt"])
            .sort_direction("direction", Some(&self.direction));
    }
}

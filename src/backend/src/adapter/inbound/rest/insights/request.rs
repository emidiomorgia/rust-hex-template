use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::Deserialize;
use utoipa::IntoParams;

use crate::adapter::inbound::rest::error::RestError;
use crate::adapter::inbound::rest::extract::{PathParam, QueryParams};
use crate::adapter::validation::{Validate, Validator};

/// Parametri di path e querystring, raccolti insieme come con `@BeanParam`.
#[derive(Debug, Clone)]
pub struct GetCategoryInsightsRequest {
    pub category: String,
    pub simulations: i32,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SimulationsParam {
    /// Iterazioni della simulazione Monte Carlo (carico CPU)
    #[serde(default = "default_simulations")]
    #[param(
        required = false,
        default = 1_000_000,
        minimum = 1_000,
        maximum = 10_000_000,
        example = 1_000_000
    )]
    simulations: i32,
}

fn default_simulations() -> i32 {
    1_000_000
}

impl<S: Send + Sync> FromRequestParts<S> for GetCategoryInsightsRequest {
    type Rejection = RestError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, RestError> {
        let PathParam(category) = PathParam::from_request_parts(parts, state).await?;
        let QueryParams(SimulationsParam { simulations }) =
            QueryParams::from_request_parts(parts, state).await?;
        Ok(Self {
            category,
            simulations,
        })
    }
}

impl Validate for GetCategoryInsightsRequest {
    fn validate(&self, validator: &mut Validator) {
        validator
            .not_blank("category", Some(&self.category))
            .size("category", Some(&self.category), 0, 100)
            .min("simulations", Some(self.simulations.into()), 1_000)
            .max("simulations", Some(self.simulations.into()), 10_000_000);
    }
}

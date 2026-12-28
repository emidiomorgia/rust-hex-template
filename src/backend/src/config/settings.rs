use std::env;
use std::net::SocketAddr;
use std::str::FromStr;
use std::time::Duration;

use bigdecimal::BigDecimal;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::domain::exception::BoxError;

/// Configurazione dell'applicazione. I default puntano a `docker-compose.dev-runtime.yml`.
#[derive(Debug, Clone)]
pub struct Settings {
    pub http_addr: SocketAddr,
    /// URL di PostgreSQL, credenziali comprese; unico per i due stack.
    pub database_url: String,
    pub mongo_url: String,
    pub kafka_bootstrap_servers: String,
    pub cors_origins: Vec<String>,
    /// Oltre questo tempo gli insight rispondono 503 `INSIGHTS_TIMEOUT`.
    pub insights_timeout: Duration,
    /// Quota massima della giacenza di uno SKU prenotabile da un cliente, in (0, 1].
    pub max_customer_share: BigDecimal,
}

impl Settings {
    pub fn from_env() -> Result<Self, BoxError> {
        Ok(Self {
            http_addr: parse("HTTP_ADDR", "0.0.0.0:8080")?,
            database_url: with_credentials(
                &var("DB_URL", "postgresql://localhost:5432/catalog"),
                &var("DB_USERNAME", "catalog"),
                &var("DB_PASSWORD", "catalog"),
            )?,
            mongo_url: var("MONGO_URL", "mongodb://localhost:27017"),
            kafka_bootstrap_servers: var("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092"),
            cors_origins: var(
                "CORS_ORIGINS",
                "http://localhost:5173,http://localhost:4173,http://localhost:3000",
            )
            .split(',')
            .map(|origin| origin.trim().to_owned())
            .filter(|origin| !origin.is_empty())
            .collect(),
            insights_timeout: Duration::from_secs(parse("INSIGHTS_TIMEOUT", "10")?),
            max_customer_share: parse("MAX_CUSTOMER_SHARE", "0.5")?,
        })
    }
}

fn var(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

fn parse<T: FromStr<Err: std::fmt::Display>>(name: &str, default: &str) -> Result<T, BoxError> {
    var(name, default)
        .parse()
        .map_err(|e| format!("{name} non valida: {e}").into())
}

fn with_credentials(url: &str, username: &str, password: &str) -> Result<String, BoxError> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or("DB_URL non valida: atteso postgresql://host:porta/database")?;
    let username = utf8_percent_encode(username, NON_ALPHANUMERIC);
    let password = utf8_percent_encode(password, NON_ALPHANUMERIC);
    Ok(format!("{scheme}://{username}:{password}@{rest}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_encoded_into_the_url() {
        let url = with_credentials("postgresql://db:5432/catalog", "app", "p@ss/1").unwrap();
        assert_eq!(url, "postgresql://app:p%40ss%2F1@db:5432/catalog");
        assert!(with_credentials("db:5432", "a", "b").is_err());
    }
}

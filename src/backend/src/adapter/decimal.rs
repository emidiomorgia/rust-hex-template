//! `BigDecimal` come numero JSON (`#[serde(with = "decimal")]`), senza passare da `f64`:
//! cifre e scala restano quelle del valore, in lettura e in scrittura.

use std::str::FromStr;

use bigdecimal::BigDecimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use serde_json::Number;

fn to_number<E: ser::Error>(value: &BigDecimal) -> Result<Number, E> {
    Number::from_str(&value.to_plain_string()).map_err(E::custom)
}

fn from_number<E: de::Error>(number: &Number) -> Result<BigDecimal, E> {
    BigDecimal::from_str(&number.to_string()).map_err(E::custom)
}

pub fn serialize<S: Serializer>(value: &BigDecimal, serializer: S) -> Result<S::Ok, S::Error> {
    to_number::<S::Error>(value)?.serialize(serializer)
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BigDecimal, D::Error> {
    from_number(&Number::deserialize(deserializer)?)
}

/// Come sopra per `Option<BigDecimal>`; aggiungere `default` se il campo puo' mancare.
pub mod option {
    use super::*;

    pub fn serialize<S: Serializer>(
        value: &Option<BigDecimal>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => super::serialize(value, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<BigDecimal>, D::Error> {
        Option::<Number>::deserialize(deserializer)?
            .map(|n| from_number(&n))
            .transpose()
    }
}

/// `Option<BigDecimal>` da un parametro in querystring.
pub mod query {
    use super::*;

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<BigDecimal>, D::Error> {
        Option::<String>::deserialize(deserializer)?
            .map(|s| BigDecimal::from_str(&s).map_err(de::Error::custom))
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Price {
        #[serde(with = "super")]
        price: BigDecimal,
        #[serde(default, with = "super::option")]
        max: Option<BigDecimal>,
    }

    #[test]
    fn keeps_digits_and_scale() {
        let json = r#"{"price":89.90,"max":null}"#;
        let value: Price = serde_json::from_str(json).unwrap();
        assert_eq!(value.price.to_plain_string(), "89.90");
        assert_eq!(serde_json::to_string(&value).unwrap(), json);
        assert!(serde_json::from_str::<Price>(r#"{"price":"89.90"}"#).is_err());
    }
}

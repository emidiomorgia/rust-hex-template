//! Vincoli e messaggi di Bean Validation, condivisi dalle request REST e dai messaggi Kafka.
//!
//! Come in Bean Validation un valore assente e' valido per tutti i vincoli tranne `not_null` e `not_blank`.

use std::sync::LazyLock;

use bigdecimal::{BigDecimal, Signed};
use regex::Regex;

/// Codice alfanumerico con trattino e underscore (SKU, codici fornitore e cliente).
pub const CODE_PATTERN: &str = "^[A-Za-z0-9_-]+$";

static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(CODE_PATTERN).expect("valid pattern"));
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[^\s@,;:<>()\[\]\\\x22]{1,64}@[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?(\.[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?)*$")
        .expect("valid pattern")
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub field: String,
    pub message: String,
}

/// Raccoglie tutte le violazioni di un oggetto. `path` e' il prefisso dei campi, es. `create.request`.
#[derive(Debug)]
pub struct Validator {
    path: String,
    violations: Vec<Violation>,
}

/// Oggetto con vincoli dichiarati.
pub trait Validate {
    fn validate(&self, validator: &mut Validator);

    /// Tutte le violazioni, con i campi prefissati da `path`; lista vuota se l'oggetto e' valido.
    fn violations(&self, path: &str) -> Vec<Violation> {
        let mut validator = Validator::new(path);
        self.validate(&mut validator);
        validator.into_violations()
    }
}

impl Validator {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            violations: Vec::new(),
        }
    }

    pub fn into_violations(self) -> Vec<Violation> {
        self.violations
    }

    pub fn reject(&mut self, field: &str, message: impl Into<String>) {
        let field = if self.path.is_empty() {
            field.to_owned()
        } else {
            format!("{}.{field}", self.path)
        };
        self.violations.push(Violation {
            field,
            message: message.into(),
        });
    }

    fn check(&mut self, valid: bool, field: &str, message: impl FnOnce() -> String) -> &mut Self {
        if !valid {
            self.reject(field, message());
        }
        self
    }

    pub fn not_null<T>(&mut self, field: &str, value: &Option<T>) -> &mut Self {
        self.check(value.is_some(), field, || "must not be null".into())
    }

    pub fn not_blank(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        let valid = value.is_some_and(|v| !v.trim().is_empty());
        self.check(valid, field, || "must not be blank".into())
    }

    /// Lunghezza in unita' UTF-16, come `String.length()`.
    pub fn size(&mut self, field: &str, value: Option<&str>, min: usize, max: usize) -> &mut Self {
        let valid = value.is_none_or(|v| (min..=max).contains(&v.encode_utf16().count()));
        self.check(valid, field, || size_message(min, max))
    }

    pub fn list_size<T>(&mut self, field: &str, value: Option<&[T]>, max: usize) -> &mut Self {
        let valid = value.is_none_or(|v| v.len() <= max);
        self.check(valid, field, || size_message(0, max))
    }

    /// Vincolo `CODE_PATTERN`.
    pub fn code(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        let valid = value.is_none_or(|v| CODE.is_match(v));
        self.check(valid, field, || pattern_message(CODE_PATTERN))
    }

    /// Paese: due lettere ASCII.
    pub fn country(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        let valid =
            value.is_none_or(|v| v.len() == 2 && v.bytes().all(|b| b.is_ascii_alphabetic()));
        self.check(valid, field, || pattern_message("^[A-Za-z]{2}$"))
    }

    pub fn email(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        let valid = value.is_none_or(|v| v.is_empty() || EMAIL.is_match(v));
        self.check(valid, field, || {
            "must be a well-formed email address".into()
        })
    }

    /// Uno dei valori ammessi. Il messaggio riporta il pattern dell'originale, es. `name|price`.
    pub fn one_of(&mut self, field: &str, value: Option<&str>, allowed: &[&str]) -> &mut Self {
        let valid = value.is_none_or(|v| allowed.contains(&v));
        self.check(valid, field, || pattern_message(&allowed.join("|")))
    }

    /// Direzione di ordinamento: `asc` o `desc`, senza distinguere maiuscole.
    pub fn sort_direction(&mut self, field: &str, value: Option<&str>) -> &mut Self {
        let valid =
            value.is_none_or(|v| v.eq_ignore_ascii_case("asc") || v.eq_ignore_ascii_case("desc"));
        self.check(valid, field, || pattern_message("(?i)asc|desc"))
    }

    pub fn min(&mut self, field: &str, value: Option<i64>, min: i64) -> &mut Self {
        let valid = value.is_none_or(|v| v >= min);
        self.check(valid, field, || {
            format!("must be greater than or equal to {min}")
        })
    }

    pub fn max(&mut self, field: &str, value: Option<i64>, max: i64) -> &mut Self {
        let valid = value.is_none_or(|v| v <= max);
        self.check(valid, field, || {
            format!("must be less than or equal to {max}")
        })
    }

    pub fn positive(&mut self, field: &str, value: Option<i64>) -> &mut Self {
        let valid = value.is_none_or(|v| v > 0);
        self.check(valid, field, || "must be greater than 0".into())
    }

    pub fn positive_or_zero(&mut self, field: &str, value: Option<i64>) -> &mut Self {
        self.min(field, value, 0)
    }

    /// `@DecimalMin("0.00")`
    pub fn decimal_not_negative(&mut self, field: &str, value: Option<&BigDecimal>) -> &mut Self {
        let valid = value.is_none_or(|v| !v.is_negative());
        self.check(valid, field, || {
            "must be greater than or equal to 0.00".into()
        })
    }

    /// `@Digits`: gli zeri finali della parte decimale non contano.
    pub fn digits(
        &mut self,
        field: &str,
        value: Option<&BigDecimal>,
        integer: u64,
        fraction: i64,
    ) -> &mut Self {
        let valid = value.is_none_or(|v| {
            let v = v.normalized();
            let scale = v.fractional_digit_count();
            scale <= fraction && v.digits() as i64 - scale <= integer as i64
        });
        self.check(valid, field, || {
            format!("numeric value out of bounds (<{integer} digits>.<{fraction} digits> expected)")
        })
    }
}

fn size_message(min: usize, max: usize) -> String {
    format!("size must be between {min} and {max}")
}

fn pattern_message(pattern: &str) -> String {
    format!("must match \"{pattern}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(check: impl FnOnce(&mut Validator)) -> Vec<String> {
        let mut validator = Validator::new("create.request");
        check(&mut validator);
        let violations = validator.into_violations();
        violations.into_iter().map(|v| v.message).collect()
    }

    #[test]
    fn violations_carry_the_full_path() {
        let mut validator = Validator::new("create.request");
        validator.not_blank("sku", Some(" "));
        assert_eq!(
            validator.into_violations(),
            [Violation {
                field: "create.request.sku".into(),
                message: "must not be blank".into()
            }]
        );
    }

    #[test]
    fn missing_values_violate_only_presence_constraints() {
        assert!(
            messages(|v| {
                v.size("f", None, 1, 2).code("f", None).email("f", None);
                v.min("f", None, 1).digits("f", None, 1, 1);
            })
            .is_empty()
        );
        assert_eq!(
            messages(|v| {
                v.not_null::<i32>("f", &None);
            }),
            ["must not be null"]
        );
    }

    #[test]
    fn digits_bounds() {
        let ok = ["0", "0.01", "9999999999.99", "19.900", "1000"];
        let ko = ["0.001", "10000000000"];
        let check = |s: &str| {
            let d: BigDecimal = s.parse().unwrap();
            messages(|v| {
                v.digits("price", Some(&d), 10, 2);
            })
            .is_empty()
        };
        assert!(ok.into_iter().all(check));
        assert!(!ko.into_iter().any(check));
    }

    #[test]
    fn email_format() {
        let check = |s: &str| {
            messages(|v| {
                v.email("email", Some(s));
            })
            .is_empty()
        };
        assert!(
            ["ordini@periferiche.it", "a.b+c@localhost"]
                .into_iter()
                .all(check)
        );
        assert!(
            !["non-una-email", "a@", "@b.it", "a b@c.it", "a@b..it"]
                .into_iter()
                .any(check)
        );
    }
}

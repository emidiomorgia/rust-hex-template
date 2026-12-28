use chrono::{DateTime, Utc};

/// Orologio iniettato nei service: di sistema in produzione, controllabile nei test.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

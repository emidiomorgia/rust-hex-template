use chrono::{DateTime, Utc};

use crate::application::clock::Clock;

/// Orologio di sistema, in UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

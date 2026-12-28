//! Composizione dell'applicazione: configurazione, pool, wiring delle dipendenze, server HTTP.

mod app;
mod clock;
mod executor;
mod openapi;
mod settings;
mod wiring;

pub use app::App;
pub use clock::SystemClock;
pub use settings::Settings;

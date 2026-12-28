use std::sync::LazyLock;

use catalog::adapter::outbound::persistence::mongo::DATABASE;
use catalog::adapter::outbound::persistence::postgres::diesel::{PgPool, run_migrations};
use diesel::r2d2::{ConnectionManager, Pool};

use crate::common::{RUNTIME, start_mongo, start_postgres};

/// URL di PostgreSQL, con lo schema gia' creato. Va letto da un thread senza runtime attivo.
pub static POSTGRES_URL: LazyLock<String> = LazyLock::new(|| {
    let url = on_shared_runtime(start_postgres());
    run_migrations(&pool(&url)).expect("migrations");
    url
});

pub static MONGO_URL: LazyLock<String> = LazyLock::new(|| on_shared_runtime(start_mongo()));

fn on_shared_runtime<T: Send + 'static>(work: impl Future<Output = T> + Send + 'static) -> T {
    std::thread::spawn(|| RUNTIME.block_on(work))
        .join()
        .expect("container started")
}

fn pool(url: &str) -> PgPool {
    Pool::builder()
        .max_size(4)
        .min_idle(Some(0))
        .build(ConnectionManager::new(url))
        .expect("pool")
}

/// Pool Diesel sul database di test.
pub fn diesel_pool() -> PgPool {
    pool(&POSTGRES_URL)
}

/// Pool SQLx sul database di test: uno per test, perche' e' legato al runtime che lo crea.
pub async fn sqlx_pool() -> sqlx::PgPool {
    sqlx::PgPool::connect(&POSTGRES_URL).await.expect("pool")
}

pub fn sync_mongo() -> mongodb::sync::Database {
    let client = mongodb::sync::Client::with_uri_str(&*MONGO_URL).expect("client");
    client.database(DATABASE)
}

pub async fn async_mongo() -> mongodb::Database {
    let client = mongodb::Client::with_uri_str(&*MONGO_URL)
        .await
        .expect("client");
    client.database(DATABASE)
}

/// Valore univoco, per non interferire con i dati degli altri test.
pub fn unique(prefix: &str) -> String {
    format!("{prefix}-{}", &uuid::Uuid::new_v4().to_string()[..8])
}

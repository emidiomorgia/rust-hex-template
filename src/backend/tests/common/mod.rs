//! Container di test, equivalente dei Dev Services: avviati una volta per binario, su porte casuali,
//! e rimossi all'uscita del processo.

use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};

use testcontainers_modules::mongo::Mongo;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::core::IntoContainerPort;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, Image, ImageExt};
use tokio::runtime::Runtime;

/// Runtime condiviso: vive quanto il processo, a differenza di quello di ogni `#[tokio::test]`.
pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    use_active_docker_context();
    Runtime::new().expect("tokio runtime")
});

/// testcontainers non legge il contesto attivo di Docker (es. Docker Desktop, che ha un socket proprio):
/// glielo si passa con `DOCKER_HOST`, se non e' gia' impostata.
fn use_active_docker_context() {
    if std::env::var_os("DOCKER_HOST").is_some() {
        return;
    }
    let output = Command::new("docker")
        .args([
            "context",
            "inspect",
            "--format",
            "{{.Endpoints.docker.Host}}",
        ])
        .output();
    let host = output.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    if let Ok(host) = host
        && !host.is_empty()
    {
        // SAFETY: avviene una sola volta, prima di avviare il runtime e i container
        unsafe { std::env::set_var("DOCKER_HOST", host) };
    }
}

static CONTAINER_IDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

extern "C" fn remove_containers() {
    let ids = CONTAINER_IDS
        .lock()
        .map(|ids| ids.clone())
        .unwrap_or_default();
    let _ = Command::new("docker")
        .args(["rm", "--force", "--volumes"])
        .args(ids)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Le variabili statiche non vengono mai rilasciate: la rimozione avviene in `atexit`.
pub fn keep_until_exit<I: Image>(container: ContainerAsync<I>) {
    let mut ids = CONTAINER_IDS.lock().expect("container ids");
    if ids.is_empty() {
        // SAFETY: la funzione registrata non riceve dati e non puo' andare in panic
        unsafe { libc::atexit(remove_containers) };
    }
    ids.push(container.id().to_owned());
    std::mem::forget(container);
}

pub async fn start_postgres() -> String {
    let container = Postgres::default()
        .with_db_name("catalog")
        .with_user("catalog")
        .with_password("catalog")
        .with_tag("17")
        .start()
        .await
        .expect("PostgreSQL container");
    let port = container
        .get_host_port_ipv4(5432.tcp())
        .await
        .expect("port");
    keep_until_exit(container);
    format!("postgresql://catalog:catalog@127.0.0.1:{port}/catalog")
}

pub async fn start_mongo() -> String {
    let container = Mongo::default()
        .with_tag("8.0")
        .start()
        .await
        .expect("MongoDB container");
    let port = container
        .get_host_port_ipv4(27017.tcp())
        .await
        .expect("port");
    keep_until_exit(container);
    format!("mongodb://127.0.0.1:{port}")
}

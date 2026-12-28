use catalog::config::{App, Settings};
use tokio::net::TcpListener;
use tokio::signal;
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let settings = Settings::from_env()?;
    let app = App::start(&settings).await?;
    let listener = TcpListener::bind(settings.http_addr).await?;
    tracing::info!("In ascolto su http://{}", listener.local_addr()?);

    let shutdown = app.shutdown_token();
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::spawn(async move {
        tokio::select! {
            _ = signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
        tracing::info!("Arresto in corso");
        shutdown.cancel();
    });
    app.serve(listener).await
}

use std::{error::Error, net::SocketAddr, time::Duration};

use shortener_dal::{Database, DatabaseConfig};
use shortener_server::{AppState, Config, routes};
use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `.env` is optional; real environment variables always win.
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,tower_http=info")),
        )
        .init();

    let config = Config::from_env()?;
    tracing::info!(addr = %config.bind_addr, base_url = %config.base_url, "starting shortener");

    // --- data layer -------------------------------------------------------
    ensure_sqlite_dir(&config.database_url)?;
    let db = Database::connect(&DatabaseConfig {
        url: config.database_url.clone(),
        max_connections: config.db_max_connections,
    })
    .await?;
    db.migrate().await?;

    // --- composition root ---------------------------------------------------
    let bind_addr = config.bind_addr;
    let (state, click_worker) = AppState::build(db.repositories(), config);
    let click_task = tokio::spawn(click_worker.run());
    let maintenance_task = tokio::spawn(state.clone().run_maintenance(Duration::from_secs(300)));

    // --- networking ---------------------------------------------------------
    let app = routes::router(state);
    let listener = TcpListener::bind(bind_addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // --- orderly shutdown ---------------------------------------------------
    // `app` (and with it every ClickRecorder) is gone now, so the click worker
    // sees a closed channel, flushes its buffer and returns.
    tracing::info!("server stopped, flushing pending clicks");
    maintenance_task.abort();
    if tokio::time::timeout(Duration::from_secs(10), click_task).await.is_err() {
        tracing::warn!("click worker did not finish in time");
    }
    db.close().await;
    tracing::info!("bye");
    Ok(())
}

/// Creates the parent directory of a `sqlite://path/to/file.db` URL.
fn ensure_sqlite_dir(url: &str) -> std::io::Result<()> {
    let path = url
        .trim_start_matches("sqlite://")
        .trim_start_matches("sqlite:")
        .split('?')
        .next()
        .unwrap_or_default();
    if path.is_empty() || path.starts_with(':') {
        return Ok(()); // in-memory database
    }
    match std::path::Path::new(path).parent() {
        Some(dir) if !dir.as_os_str().is_empty() => std::fs::create_dir_all(dir),
        _ => Ok(()),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}


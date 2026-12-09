//! A tiny HTTP app used to learn Docker + Kubernetes.
//!
//! Each concept maps to one small piece of code:
//! - Config from env vars     -> ConfigMap / `docker run -e`
//! - Hostname in the response -> see which Pod handled the request (Service load balancing)
//! - /healthz and /readyz     -> liveness / readiness probes
//! - SIGTERM handling         -> graceful shutdown when a Pod is stopped

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::{env, net::SocketAddr};

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use tokio::{net::TcpListener, signal};

#[derive(Clone)]
struct AppState {
    // Inside a container: HOSTNAME is the container id (Docker) or the Pod name (Kubernetes)
    hostname: Arc<str>,
    greeting: Arc<str>,
    // In-memory counter: every replica has its OWN counter (containers are isolated)
    hits: Arc<AtomicU64>,
}

#[derive(Serialize)]
struct Hello {
    greeting: String,
    served_by: String,
    hits_on_this_instance: u64,
}

async fn hello(State(state): State<AppState>) -> Json<Hello> {
    let hits = state.hits.fetch_add(1, Ordering::Relaxed) + 1;
    Json(Hello {
        greeting: state.greeting.to_string(),
        served_by: state.hostname.to_string(),
        hits_on_this_instance: hits,
    })
}

async fn healthz() -> &'static str {
    "ok"
}

async fn readyz() -> &'static str {
    "ready"
}

#[tokio::main]
async fn main() {
    // configuration comes from env, not from the image
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let greeting = env::var("GREETING").unwrap_or_else(|_| "Hello from Rust".to_string());
    let hostname = env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_string());

    let state = AppState {
        hostname: hostname.into(),
        greeting: greeting.into(),
        hits: Arc::new(AtomicU64::new(0)),
    };

    let app = Router::new()
        .route("/", get(hello))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .with_state(state);

    // IMPORTANT: bind to 0.0.0.0, not 127.0.0.1.
    // 127.0.0.1 inside a container is only reachable from inside that container.
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind tcp listener");
    println!("listening on {addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
}

// Docker and Kubernetes stop a container by sending SIGTERM (then SIGKILL after a timeout).
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler")
    };

    let sigterm = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = sigterm => {},
    }
    println!("signal received, shutting down...");
}

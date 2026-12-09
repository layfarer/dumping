//! A tiny HTTP app that OpenTofu deploys as Docker containers.
//! Everything it knows about itself comes from env vars set by the infra code.

use std::{env, net::SocketAddr, sync::Arc};

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use tokio::{net::TcpListener, signal};

#[derive(Clone, Serialize)]
struct Info {
    greeting: String,
    environment: String,
    instance: String,
}

fn var_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

async fn show_info(State(info): State<Arc<Info>>) -> Json<Info> {
    Json((*info).clone())
}

#[tokio::main]
async fn main() {
    let info = Arc::new(Info {
        greeting: var_or("GREETING", "hello"),
        environment: var_or("ENVIRONMENT", "local"),
        instance: var_or("INSTANCE", "standalone"),
    });

    let app = Router::new().route("/", get(show_info)).with_state(info);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = TcpListener::bind(addr).await.expect("failed to bind");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let mut term = signal::unix::signal(signal::unix::SignalKind::terminate())
                .expect("failed to install SIGTERM handler");
            tokio::select! {
                _ = signal::ctrl_c() => {},
                _ = term.recv() => {},
            }
        })
        .await
        .expect("server error");
}

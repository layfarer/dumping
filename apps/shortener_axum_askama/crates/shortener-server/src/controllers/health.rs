use axum::{extract::State, http::StatusCode};

use crate::state::AppState;

/// `GET /healthz`: liveness + database reachability (for load balancers).
pub async fn healthz(State(state): State<AppState>) -> (StatusCode, &'static str) {
    match state.health.ping().await {
        Ok(()) => (StatusCode::OK, "ok"),
        Err(err) => {
            tracing::error!("health check failed: {err}");
            (StatusCode::SERVICE_UNAVAILABLE, "database unavailable")
        }
    }
}

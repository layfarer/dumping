//! The hot path: `GET /{code}` -> 307 to the target.
use axum::{
    extract::{Path, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Redirect, Response},
};
use chrono::Utc;
use shortener_core::{CoreError, model::ClickEvent, validation};

use crate::{AppState, error::AppError};

fn header_text(headers: &HeaderMap, name: header::HeaderName, max: usize) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(max).collect())
}

pub async fn follow(
    State(state): State<AppState>,
    Path(code): Path<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !validation::is_plausible_code(&code) {
        return Err(CoreError::NotFound.into());
    }
    let target = state.cache.resolve(&code).await?;

    state.clicks.record(ClickEvent {
        link_id: target.link_id,
        at: Utc::now(),
        referer: header_text(&headers, header::REFERER, 512),
        user_agent: header_text(&headers, header::USER_AGENT, 256),
    });

    // 307 (not 301/308): browsers must not cache it forever, otherwise deleted or expired
    // links would keep working and clicks would stop being counted.
    Ok(Redirect::temporary(&target.target_url).into_response())
}

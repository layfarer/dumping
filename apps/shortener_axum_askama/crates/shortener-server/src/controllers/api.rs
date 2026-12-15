//! A small JSON API (same session cookie as the web UI).
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use shortener_core::{
    model::{Link, LinkQuery},
    service::CreateLink,
};

use crate::{
    auth::CurrentUser, error::ApiError, forms::ListParams, state::AppState, views::short_url,
};

#[derive(Debug, Deserialize)]
pub struct CreateLinkRequest {
    pub url: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub ttl_days: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct LinkResponse {
    pub id: i64,
    pub code: String,
    pub short_url: String,
    pub target_url: String,
    pub click_count: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl LinkResponse {
    fn new(link: Link, state: &AppState) -> Self {
        Self {
            short_url: short_url(&state.config.base_url, &link.code),
            id: link.id,
            code: link.code,
            target_url: link.target_url,
            click_count: link.click_count,
            created_at: link.created_at,
            expires_at: link.expires_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub items: Vec<LinkResponse>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
}

/// `POST /api/v1/links`
pub async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Json(req): Json<CreateLinkRequest>,
) -> Result<(StatusCode, Json<LinkResponse>), ApiError> {
    let link = state
        .links
        .create(
            user.id,
            CreateLink {
                target_url: req.url,
                alias: req.alias,
                ttl_days: req.ttl_days,
            },
        )
        .await?;
    state.cache.invalidate(&link.code).await;
    Ok((StatusCode::CREATED, Json(LinkResponse::new(link, &state))))
}

/// `GET /api/v1/links?q=&page=&per_page=`
pub async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(params): Query<ListParams>,
) -> Result<Json<ListResponse>, ApiError> {
    let page = state
        .links
        .list(
            user.id,
            LinkQuery {
                search: params.q,
                page: params.page.unwrap_or(1),
                per_page: params.per_page.unwrap_or(20),
            },
        )
        .await?;
    Ok(Json(ListResponse {
        total: page.total,
        page: page.page,
        per_page: page.per_page,
        items: page
            .items
            .into_iter()
            .map(|l| LinkResponse::new(l, &state))
            .collect(),
    }))
}

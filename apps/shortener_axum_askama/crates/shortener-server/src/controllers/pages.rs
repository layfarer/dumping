use askama::Template;
use axum::{
    extract::State,
    response::{IntoResponse, Redirect, Response},
};
use shortener_core::model::LinkQuery;

use crate::{
    auth::{CurrentUser, MaybeUser},
    controllers::render,
    error::AppError,
    state::AppState,
    views::{DashboardPage, IndexPage, LinkRow, LinkRows},
};

pub const DASHBOARD_PAGE_SIZE: u64 = 20;

pub async fn index(MaybeUser(user): MaybeUser) -> Result<Response, AppError> {
    Ok(render(IndexPage {
        user_email: user.map(|u| u.email),
    })?
    .into_response())
}

pub async fn dashboard(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Response, AppError> {
    let page = state
        .links
        .list(
            user.id,
            LinkQuery {
                search: None,
                page: 1,
                per_page: DASHBOARD_PAGE_SIZE,
            },
        )
        .await?;
    let rows = LinkRows {
        next_page: page.has_more().then_some(2),
        rows: page
            .items
            .iter()
            .map(|l| LinkRow::new(l, &state.config.base_url))
            .collect(),
        q: String::new(),
        first_page: true,
    };
    Ok(render(DashboardPage {
        user_email: Some(user.email),
        rows_html: rows.render()?,
    })?
    .into_response())
}

pub fn to_dashboard() -> Response {
    Redirect::to("/dashboard").into_response()
}

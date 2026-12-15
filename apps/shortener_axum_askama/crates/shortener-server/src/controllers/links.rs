//! htmx endpoints: they return HTML *fragments*, not full pages.
use askama::Template;
use axum::{
    Form,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
};
use shortener_core::{CoreError, model::LinkQuery, service::CreateLink};

use crate::{
    auth::CurrentUser,
    controllers::{is_htmx, pages::DASHBOARD_PAGE_SIZE, render},
    error::AppError,
    forms::{CreateLinkForm, ListParams},
    state::AppState,
    views::{FormError, LinkRow, LinkRows},
};

/// `POST /links` -> the new `<tr>` (prepended to the table by htmx), or a 422
/// error fragment that htmx retargets into `#create-error`.
pub async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Form(form): Form<CreateLinkForm>,
) -> Result<Response, AppError> {
    let input = CreateLink {
        target_url: form.url,
        alias: form.alias,
        ttl_days: form.ttl_days,
    };
    match state.links.create(user.id, input).await {
        Ok(link) => {
            // The code may have been negatively cached just before it existed.
            state.cache.invalidate(&link.code).await;
            let row = LinkRow::new(&link, &state.config.base_url);
            Ok((StatusCode::CREATED, render(row)?).into_response())
        }
        Err(err @ (CoreError::Validation(_) | CoreError::Conflict(_))) => {
            let fragment = FormError {
                message: err.to_string(),
            }
            .render()?;
            Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                [
                    (
                        HeaderName::from_static("hx-retarget"),
                        HeaderValue::from_static("#create-error"),
                    ),
                    (
                        HeaderName::from_static("hx-reswap"),
                        HeaderValue::from_static("innerHTML"),
                    ),
                ],
                Html(fragment),
            )
                .into_response())
        }
        Err(other) => Err(other.into()),
    }
}

/// `GET /links?q=&page=` -> table rows (search box + infinite scroll).
pub async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    headers: HeaderMap,
    Query(params): Query<ListParams>,
) -> Result<Response, AppError> {
    if !is_htmx(&headers) {
        return Ok(Redirect::to("/dashboard").into_response());
    }
    let page_no = params.page.unwrap_or(1).max(1);
    let q = params.q.unwrap_or_default();
    let page = state
        .links
        .list(
            user.id,
            LinkQuery {
                search: Some(q.clone()),
                page: page_no,
                per_page: DASHBOARD_PAGE_SIZE,
            },
        )
        .await?;
    let rows = LinkRows {
        next_page: page.has_more().then_some(page_no + 1),
        rows: page
            .items
            .iter()
            .map(|l| LinkRow::new(l, &state.config.base_url))
            .collect(),
        q: q.trim().to_owned(),
        first_page: page_no == 1,
    };
    Ok(render(rows)?.into_response())
}

/// `DELETE /links/{id}` -> empty body; htmx swaps the row out (`outerHTML`).
pub async fn delete(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let link = state.links.delete(user.id, id).await?;
    state.cache.invalidate(&link.code).await;
    Ok(StatusCode::OK.into_response())
}

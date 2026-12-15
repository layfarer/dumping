//! Controllers: thin adapters from HTTP to the services in `shortener-core`.
//! They parse input, call a service, and choose how to render the result.
pub mod account;
pub mod api;
pub mod assets;
pub mod health;
pub mod links;
pub mod pages;
pub mod redirect;

use askama::Template;
use axum::{http::HeaderMap, response::Html};

use crate::error::AppError;

/// Renders a template into an HTML response.
pub(crate) fn render<T: Template>(template: T) -> Result<Html<String>, AppError> {
    Ok(Html(template.render()?))
}

/// True for requests issued by htmx (it always sends `HX-Request: true`).
pub(crate) fn is_htmx(headers: &HeaderMap) -> bool {
    headers.contains_key("hx-request")
}

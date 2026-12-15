//! HTTP-facing error type. Convert domain errors into responses.
use askama::Template;
use axum::{
    Json,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use shortener_core::CoreError;

use crate::views::ErrorPage;

pub fn status_of(err: &CoreError) -> StatusCode {
    use CoreError::*;
    match err {
        Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
        InvalidCredentials | Unauthorized => StatusCode::UNAUTHORIZED,
        NotFound => StatusCode::NOT_FOUND,
        Conflict(_) => StatusCode::CONFLICT,
        Gone => StatusCode::GONE,
        Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Message that is safe to show to end users (never leak internals).
fn public_message(err: &CoreError) -> String {
    match err {
        CoreError::Internal(_) => "Something went wrong".to_string(),
        CoreError::NotFound => "404 NOT_FOUND".to_string(),
        other => other.to_string(),
    }
}

/// Error type of HTML controllers: render a friendly error page.
#[derive(Debug)]
pub enum AppError {
    Core(CoreError),
    Render(askama::Error),
}

impl From<CoreError> for AppError {
    fn from(err: CoreError) -> Self {
        Self::Core(err)
    }
}

impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        Self::Render(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, title, message) = match &self {
            AppError::Core(err) => {
                let status = status_of(err);
                if let CoreError::Internal(detail) = err {
                    tracing::error!("internal error: {detail}");
                }
                let title = status.canonical_reason().unwrap_or("Error").to_owned();
                (status, title, public_message(err))
            }
            AppError::Render(err) => {
                tracing::error!("template rendering failed: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_owned(),
                    "Something went wrong. Please try again".to_owned(),
                )
            }
        };
        let page = ErrorPage {
            user_email: None,
            status: status.as_u16(),
            title,
            message,
        };
        match page.render() {
            Ok(html) => (status, Html(html)).into_response(),
            Err(_) => (status, "error").into_response(),
        }
    }
}

/// Error type of JSON API controllers.
#[derive(Debug)]
pub struct ApiError(pub CoreError);

impl From<CoreError> for ApiError {
    fn from(err: CoreError) -> Self {
        Self(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if let CoreError::Internal(detail) = &self.0 {
            tracing::error!("internal error: {detail}");
        }
        let status = status_of(&self.0);
        (
            status,
            Json(serde_json::json!({ "error": public_message(&self.0) })),
        )
            .into_response()
    }
}

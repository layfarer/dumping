//! HTTP-facing error type. Convert domain errors into responses.
use askama::Template;
use axum::{
    Json,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use shortener_core::CoreError;

use crate::views::ErrorPage;

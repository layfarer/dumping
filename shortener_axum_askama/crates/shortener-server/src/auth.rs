//! Session cookie handling and the authentication extractors.
//!
//! * [`MaybeUser`]   - never reject. `None` when logged out.
//! * [`CurrentUser`] - reject unauthenticated requests: `/api/*` get a JSON.
//!   401, htmx requests get `HX-Redirect: /login`, browsers get a redirect.
use axum::{
    extract::FromRequestParts,
    http::{HeaderValue, StatusCode, request::Parts},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use shortener_core::model::User;

use crate::{error::AppError, state::AppState};

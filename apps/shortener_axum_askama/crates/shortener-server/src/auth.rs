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

pub const SESSION_COOKIE: &str = "sid";

/// Build the session cookie: `HttpOnly` (invisible to JS), `SameSite=Lax`
/// (not send on cross-site POSTs) and `Secure` when served over HTTPS.
pub fn session_cookie(token: String, ttl_secs: i64, secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::seconds(ttl_secs))
        .build()
}

pub fn clear_cookie() -> Cookie<'static> {
    Cookie::build(SESSION_COOKIE).path("/").build()
}

pub struct MaybeUser(pub Option<User>);

impl FromRequestParts<AppState> for MaybeUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let Some(cookie) = jar.get(SESSION_COOKIE) else {
            return Ok(Self(None));
        };
        Ok(Self(state.auth.authenticate(cookie.value()).await?))
    }
}

pub struct CurrentUser(pub User);

pub enum AuthRejection {
    Api,
    Htmx,
    Browser,
    Failure(AppError),
}

impl IntoResponse for AuthRejection {
    fn into_response(self) -> Response {
        match self {
            AuthRejection::Api => (
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "authentication required" })),
            )
                .into_response(),
            AuthRejection::Htmx => {
                let mut res = StatusCode::UNAUTHORIZED.into_response();
                res.headers_mut()
                    .insert("HX-Redirect", HeaderValue::from_static("/login"));
                res
            }
            AuthRejection::Browser => Redirect::to("/login").into_response(),
            AuthRejection::Failure(e) => e.into_response(),
        }
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AuthRejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match MaybeUser::from_request_parts(parts, state).await {
            Ok(MaybeUser(Some(user))) => Ok(Self(user)),
            Ok(MaybeUser(None)) => Err(if parts.uri.path().starts_with("/api/") {
                AuthRejection::Api
            } else if parts.headers.contains_key("hx-request") {
                AuthRejection::Htmx
            } else {
                AuthRejection::Browser
            }),
            Err(e) => Err(AuthRejection::Failure(e)),
        }
    }
}

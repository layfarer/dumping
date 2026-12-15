//! Security-related middleware: response headers and CSRF origin checking.
use axum::{
    extract::{Request, State},
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use url::Url;

use crate::state::AppState;

const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self'; \
    script-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none';";

/// Add a strict Content-Security-Policy and a few other hardening headers.
pub async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    res
}

/// CSRF defense in depth (on top of `SameSite=Lax` session cookie):
/// state-changing requests that carry an `Origin` header must come from our
/// own origin. Requests without `Origin` (curl, API clients) are allowed. They
/// do not carry a browser's ambient credentials cross-site.
pub async fn csrf_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let safe = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe && let Some(origin) = req.headers().get(header::ORIGIN) {
        let origin_authority = origin
            .to_str()
            .ok()
            .and_then(|o| Url::parse(o).ok())
            .and_then(|u| {
                let host = u.host_str()?.to_owned();
                Some(match u.port() {
                    Some(p) => format!("{host}:{p}"),
                    None => host,
                })
            });
        let host_header = req
            .headers()
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let configured = state.config.own_authority();

        let allowed = origin_authority.as_deref().is_some_and(|o| {
            host_header.as_deref().is_some_and(|h| h.eq_ignore_ascii_case(o))
            || configured.as_deref().is_some_and(|c| c.eq_ignore_ascii_case(o))
        });
        if !allowed {
            tracing::warn!(?origin, "blocked cross-origin state-changing request");
            return (StatusCode::FORBIDDEN, "Cross-origin request blocked").into_response();
        }
    }
    next.run(req).await
}

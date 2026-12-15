//! The route table and the middleware stack.
use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    middleware::{from_fn, from_fn_with_state},
    routing::{delete, get, post},
};
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{
    controllers::{account, api, assets, health, links, pages, redirect},
    middleware::{rate_limit, security},
    state::AppState,
};

pub fn router(state: AppState) -> Router {
    let auth_limit = || from_fn_with_state(state.clone(), rate_limit::auth);
    let write_limit = || from_fn_with_state(state.clone(), rate_limit::write);

    // Only the state-changing methods get the stricter limiters.
    let routes = Router::new()
        // --- pages -------------------------------------------------------
        .route("/", get(pages::index))
        .route("/dashboard", get(pages::dashboard))
        // --- account -----------------------------------------------------
        .route(
            "/register",
            get(account::register_page).merge(post(account::register_submit).layer(auth_limit())),
        )
        .route(
            "/login",
            get(account::login_page).merge(post(account::login_submit).layer(auth_limit())),
        )
        .route("/logout", post(account::logout))
        // --- htmx fragments ----------------------------------------------
        .route(
            "/links",
            get(links::list).merge(post(links::create).layer(write_limit())),
        )
        .route("/links/{id}", delete(links::delete).layer(write_limit()))
        // --- JSON API ----------------------------------------------------
        .route(
            "/api/v1/links",
            get(api::list).merge(post(api::create).layer(write_limit())),
        )
        // --- infrastructure ----------------------------------------------
        .route("/healthz", get(health::healthz))
        .route("/static/{file}", get(assets::serve))
        .route("/favicon.ico", get(assets::favicon))
        // --- the short links themselves (must stay a catch-all) -----------
        .route("/{code}", get(redirect::follow));

    let timeout = state.config.request_timeout;
    routes
        // Request bodies are tiny (forms / small JSON): refuse anything above 16 KiB.
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(
            ServiceBuilder::new()
                // Outermost first: every request gets an id that is logged and echoed back.
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(
                    TraceLayer::new_for_http().make_span_with(|req: &Request| {
                        let id = req
                            .headers()
                            .get("x-request-id")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("-");
                        tracing::info_span!("http", method = %req.method(), path = %req.uri().path(), request_id = %id)
                    }),
                )
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(TimeoutLayer::with_status_code(axum::http::StatusCode::REQUEST_TIMEOUT, timeout))
                .layer(CompressionLayer::new())
                .layer(from_fn(security::security_headers))
                .layer(from_fn_with_state(state.clone(), rate_limit::general))
                .layer(from_fn_with_state(state.clone(), security::csrf_guard)),
        )
        .with_state(state)
}

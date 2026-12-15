//! # shortener-server
//!
//! The **networking / presentation layer**: Axum routes, controllers, htmx
//! fragments, authentication extractors, rate limiting and caching.
//!
//! ```text
//! request -> middleware (id, trace, timeout, limits, CSP, CSRF, rate limit)
//!         -> route                       -> extractor (auth)
//!         -> controller                  -> service (shortener-core)
//!         -> repository (shortener-dal)  -> SQLite
//!         -> askama template / JSON      -> response
//! ```
pub mod auth;
pub mod cache;
pub mod clicks;
pub mod config;
pub mod controllers;
pub mod error;
pub mod forms;
pub mod middleware;
pub mod routes;
pub mod state;
pub mod views;

pub use config::Config;
pub use state::AppState;

//! Runtime configuration, read from environment variables (and `.env`).
use std::{net::SocketAddr, str::FromStr, time::Duration};

use url::Url;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable {key}={value:?} is invalid: {reason}")]
    Invalid { key: &'static str, value: String, reason: String }
}

#[derive(Debug, Clone)]
pub struct Config {
    // --- networking ---
    pub bind_addr: SocketAddr,
    /// Public base URL, used to build the short links shown to users.
    pub base_url: Url,
    /// Trust `X-Forwarded-For` (only enable behind a reverse proxy we control).
    pub trust_proxy: bool,
    pub request_timeout: Duration,
}

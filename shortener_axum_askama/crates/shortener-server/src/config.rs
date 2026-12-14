//! Runtime configuration, read from environment variables (and `.env`).
use std::{net::SocketAddr, str::FromStr, time::Duration};

use url::Url;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable {key}={value:?} is invalid: {reason}")]
    Invalid {
        key: &'static str,
        value: String,
        reason: String,
    },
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
    // --- database ---
    pub database_url: String,
    pub db_max_connections: u32,
    // --- auth ---
    pub session_ttl_days: i64,
    pub cookie_secure: bool,
    // --- links ---
    pub code_length: usize,
    // --- rate limiting (per client IP) ---
    pub rate_general_per_sec: u32,
    pub rate_general_burst: u32,
    pub rate_auth_per_min: u32,
    pub rate_write_per_min: u32,
    // --- cache ---
    pub cache_capacity: u64,
    pub cache_ttl: Duration,
    pub cache_negative_ttl: Duration,
    // --- click tracking ---
    pub click_queue: usize,
    pub click_batch: usize,
    pub click_flush: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:3000".parse().unwrap(),
            base_url: Url::parse("http://localhost:3000").unwrap(),
            trust_proxy: false,
            request_timeout: Duration::from_secs(10),
            database_url: "sqlite://data/shortener.db?mode=rwc".into(),
            db_max_connections: 5,
            session_ttl_days: 14,
            cookie_secure: false,
            code_length: 7,
            rate_general_per_sec: 20,
            rate_general_burst: 60,
            rate_auth_per_min: 10,
            rate_write_per_min: 60,
            cache_capacity: 10_000,
            cache_ttl: Duration::from_secs(300),
            cache_negative_ttl: Duration::from_secs(15),
            click_queue: 10_000,
            click_batch: 100,
            click_flush: Duration::from_secs(2),
        }
    }
}

impl Config {
    /// Builds the configuration from the environment variables, falling back to
    /// [`Config::default`] for anything unset. See `.env.example`
    pub fn from_env() -> Result<Self, ConfigError> {
        let d = Self::default();
        let base_url: Url = parse("BASE_URL", d.base_url.clone())?;
        let cookie_secure = parse("COOKIE_SECURE", base_url.scheme() == "https")?;
        Ok(Self {
            bind_addr: parse("BIND_ADDR", d.bind_addr)?,
            base_url,
            trust_proxy: parse("TRUST_PROXY", d.trust_proxy)?,
            request_timeout: Duration::from_secs(parse(
                "REQUEST_TIMEOUT_SECS",
                d.request_timeout.as_secs(),
            )?),
            database_url: parse("DATABASE_URL", d.database_url)?,
            db_max_connections: parse("DB_MAX_CONNECTIONS", d.db_max_connections)?,
            session_ttl_days: parse("SESSION_TTL_DAYS", d.session_ttl_days)?,
            cookie_secure,
            code_length: parse("CODE_LENGTH", d.code_length)?,
            rate_general_per_sec: parse("RATE_GENERAL_PER_SEC", d.rate_general_per_sec)?,
            rate_general_burst: parse("RATE_GENERAL_BURST", d.rate_general_burst)?,
            rate_auth_per_min: parse("RATE_AUTH_PER_MIN", d.rate_auth_per_min)?,
            rate_write_per_min: parse("RATE_WRITE_PER_MIN", d.rate_write_per_min)?,
            cache_capacity: parse("CACHE_CAPACITY", d.cache_capacity)?,
            cache_ttl: Duration::from_secs(parse("CACHE_TTL_SECS", d.cache_ttl.as_secs())?),
            cache_negative_ttl: Duration::from_secs(parse(
                "CACHE_NEGATIVE_TTL_SECS",
                d.cache_negative_ttl.as_secs(),
            )?),
            click_queue: parse("CLICK_QUEUE", d.click_queue)?,
            click_batch: parse("CLICK_BATCH", d.click_batch)?,
            click_flush: Duration::from_millis(parse(
                "CLICK_FLUSH_MS",
                d.click_flush.as_millis() as u64,
            )?),
        })
    }

    /// Host (without port) of the public base URL.
    pub fn own_host(&self) -> Option<String> {
        self.base_url.host_str().map(str::to_owned)
    }

    /// `host[:port]` of the public base URL.
    pub fn own_authority(&self) -> Option<String> {
        let host = self.base_url.host_str()?;
        Some(match self.base_url.port() {
            Some(port) => format!("{}:{}", host, port),
            None => host.to_owned(),
        })
    }
}

fn parse<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    match std::env::var(key) {
        Err(_) => Ok(default),
        Ok(raw) if raw.trim().is_empty() => Ok(default),
        Ok(raw) => raw
            .trim()
            .parse()
            .map_err(|e: T::Err| ConfigError::Invalid {
                key,
                value: raw.clone(),
                reason: e.to_string(),
            }),
    }
}

//! Per-IP rate limiting built on `governor` (GCRA algorithm).
//!
//! Three independent limiters, each keyed by client IP:
//!
//! | limiter   | applies to                         | default             |
//! |-----------|------------------------------------|---------------------|
//! | `general` | every request (incl. redirects)    | 20 req/s, burst 60  |
//! | `auth`    | `POST /login`, `POST /register`    | 10 req/min          |
//! | `write`   | creating / deleting links          | 60 req/min          |
use std::{
    net::{IpAddr, Ipv6Addr, SocketAddr},
    num::NonZeroU32,
    sync::Arc,
};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use governor::{
    DefaultKeyedRateLimiter, Quota,
    clock::{Clock, DefaultClock},
};

use crate::{config::Config, state::AppState};

#[derive(Clone)]
pub struct RateLimiters {
    general: Arc<DefaultKeyedRateLimiter<IpAddr>>,
    auth: Arc<DefaultKeyedRateLimiter<IpAddr>>,
    write: Arc<DefaultKeyedRateLimiter<IpAddr>>,
    trust_proxy: bool,
}

fn nz(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n.max(1)).expect("max(1) never zero")
}

impl RateLimiters {
    pub fn new(config: &Config) -> Self {
        let general = Quota::per_second(nz(config.rate_general_per_sec))
            .allow_burst(nz(config.rate_general_burst));
        let auth = Quota::per_minute(nz(config.rate_auth_per_min));
        let write = Quota::per_minute(nz(config.rate_write_per_min));
        Self {
            general: Arc::new(DefaultKeyedRateLimiter::keyed(general)),
            auth: Arc::new(DefaultKeyedRateLimiter::keyed(auth)),
            write: Arc::new(DefaultKeyedRateLimiter::keyed(write)),
            trust_proxy: config.trust_proxy,
        }
    }

    /// Drop state of clients that are back to a full quota. Call periodically
    /// so the keyed stores do not grow without bound.
    pub fn cleanup(&self) {
        for limiter in [&self.general, &self.auth, &self.write] {
            limiter.retain_recent();
            limiter.shrink_to_fit();
        }
    }
}

/// Best-effort client IP. IPv6 addresses are collapsed to their /64 prefix so a
/// single host cannot dodge the limit by rotating addresses inside its subnet.
pub fn client_ip(req: &Request, trust_proxy: bool) -> IpAddr {
    let forwarded = trust_proxy
        .then(|| {
            req.headers()
                .get_all("x-forwarded-for")
                .iter()
                .next_back()?
                .to_str()
                .ok()?
                .rsplit(',')
                .next()?
                .trim()
                .parse::<IpAddr>()
                .ok()
        })
        .flatten();

    let ip = forwarded
        .or_else(|| {
            req.extensions()
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip())
        })
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));

    match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let s = v6.segments();
            IpAddr::V6(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

async fn enforce(
    limiter: &DefaultKeyedRateLimiter<IpAddr>,
    trust_proxy: bool,
    req: Request,
    next: Next,
) -> Response {
    let ip = client_ip(&req, trust_proxy);
    match limiter.check_key(&ip) {
        Ok(()) => next.run(req).await,
        Err(not_until) => {
            let wait = not_until.wait_time_from(DefaultClock::default().now());
            let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            tracing::warn!(%ip, retry_after_secs = secs, "rate limit exceeded");
            let mut res = (
                StatusCode::TOO_MANY_REQUESTS,
                "Too many request. Try again shortly",
            )
                .into_response();
            if let Ok(v) = HeaderValue::from_str(&secs.max(1).to_string()) {
                res.headers_mut().insert(header::RETRY_AFTER, v);
            }
            res
        }
    }
}

pub async fn general(State(s): State<AppState>, req: Request, next: Next) -> Response {
    enforce(&s.limiters.general, s.limiters.trust_proxy, req, next).await
}

pub async fn auth(State(s): State<AppState>, req: Request, next: Next) -> Response {
    enforce(&s.limiters.auth, s.limiters.trust_proxy, req, next).await
}

pub async fn write(State(s): State<AppState>, req: Request, next: Next) -> Response {
    enforce(&s.limiters.write, s.limiters.trust_proxy, req, next).await
}

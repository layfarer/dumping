use std::{sync::Arc, time::Duration};

use chrono::Duration as ChronoDuration;
use shortener_core::{
    repository::HealthProbe,
    service::{AuthService, LinkService, LinkServiceConfig},
};
use shortener_dal::Repositories;

use crate::{
    cache::ResolveCache,
    clicks::{self, ClickRecorder, ClickWorker},
    config::Config,
    middleware::rate_limit::RateLimiters,
};

/// Everything a handler may need. Cheap to clone.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub auth: Arc<AuthService>,
    pub links: Arc<LinkService>,
    pub cache: ResolveCache,
    pub clicks: ClickRecorder,
    pub limiters: RateLimiters,
    pub health: Arc<dyn HealthProbe>,
}

impl AppState {
    /// Wire repositories -> services -> cache / workers.
    /// This is the application's *compostition root*.
    ///
    /// Return the state and the click worker. The caller must `tokio::spawn`
    /// the worker (and await it on shutdown).
    pub fn build(repos: Repositories, config: Config) -> (Self, ClickWorker) {
        let auth = Arc::new(AuthService::new(
            repos.users.clone(),
            repos.sessions.clone(),
            ChronoDuration::days(config.session_ttl_days),
        ));
        let links = Arc::new(LinkService::new(
            repos.links.clone(),
            LinkServiceConfig {
                own_host: config.own_host(),
                code_len: config.code_length,
            },
        ));
        let cache = ResolveCache::new(
            links.clone(),
            config.cache_capacity,
            config.cache_ttl,
            config.cache_negative_ttl,
        );
        let (recorder, worker) = clicks::channel(
            repos.clicks.clone(),
            config.click_queue,
            config.click_batch,
            config.click_flush,
        );
        let limiters = RateLimiters::new(&config);

        let state = Self {
            config: Arc::new(config),
            auth,
            links,
            cache,
            clicks: recorder,
            limiters,
            health: repos.health.clone(),
        };
        (state, worker)
    }

    /// Housekeeping loop: purge expired sessions and stale rate-limiter keys.
    /// Run forever. Abort the task on shutdown.
    pub async fn run_maintenance(self, every: Duration) {
        let mut ticker = tokio::time::interval(every);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            match self.auth.purge_expired_sessions().await {
                Ok(0) => {},
                Ok(n) => tracing::info!(purged = n, "expired sessions removed"),
                Err(err) => tracing::error!("session purge failed: {err}"),
            }
            self.limiters.cleanup();
        }
    }
}

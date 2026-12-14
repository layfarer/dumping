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

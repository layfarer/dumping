//! In-memory cache in front of the redirect hot path.
//!
//! * **moka** gives a concurrent, bounded (TinuLFU) cache.
//! * `try_get_with` coalesces concurrent misses: if 1000 requests hit a cold
//!   code at once, only one database lookup runs.
//! * Misses are cached too ("negative caching") with a much shorter TTL, so
//!   scanning random codes cannot hammer the database.
//! * Entries are invalidated explicitly when a link is created or deleted.
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::Utc;
use moka::{Expiry, future::Cache};
use shortener_core::{CoreError, CoreResult, model::ResolvedLink, service::LinkService};

#[derive(Clone)]
enum Entry {
    Found(ResolvedLink),
    NotFound,
    Gone,
}

/// Per-entry TTL: positive entries live long (but never past the link's own expiry)
/// Negative entries live briefly.
struct EntryExpiry {
    positive: Duration,
    negative: Duration,
}

impl Expiry<String, Entry> for EntryExpiry {
    fn expire_after_create(
        &self,
        _key: &String,
        value: &Entry,
        _created_at: Instant,
    ) -> Option<Duration> {
        Some(match value {
            Entry::Found(link) => match link.expires_at {
                Some(at) => {
                    let remaining = (at - Utc::now()).to_std().unwrap_or(Duration::ZERO);
                    self.positive.min(remaining)
                }
                None => self.positive,
            },
            Entry::NotFound | Entry::Gone => self.negative,
        })
    }
}

#[derive(Clone)]
pub struct ResolveCache {
    inner: Cache<String, Entry>,
    links: Arc<LinkService>,
}

impl ResolveCache {
    pub fn new(
        links: Arc<LinkService>,
        capacity: u64,
        ttl: Duration,
        negative_ttl: Duration,
    ) -> Self {
        let inner = Cache::builder()
            .max_capacity(capacity)
            .expire_after(EntryExpiry {
                positive: ttl,
                negative: negative_ttl,
            })
            .build();
        Self { inner, links }
    }

    /// Resolve `code`, going to the database only on a cache miss.
    pub async fn resolve(&self, code: &str) -> CoreResult<ResolvedLink> {
        let links = self.links.clone();
        let key = code.to_owned();
        let entry = self
            .inner
            .try_get_with(key.clone(), async move {
                match links.resolve(&key).await {
                    Ok(found) => Ok(Entry::Found(found)),
                    Err(CoreError::NotFound) => Ok(Entry::NotFound),
                    Err(CoreError::Gone) => Ok(Entry::Gone),
                    Err(other) => Err(other),
                }
            })
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        match entry {
            Entry::Found(link) if link.expires_at.is_some_and(|at| at <= Utc::now()) => {
                Err(CoreError::Gone)
            }
            Entry::Found(link) => Ok(link),
            Entry::NotFound => Err(CoreError::NotFound),
            Entry::Gone => Err(CoreError::Gone),
        }
    }

    /// Must be called whenever the link behind `code` is created or deleted.
    pub async fn invalidate(&self, code: &str) {
        self.inner.invalidate(code).await;
    }

    /// Number of cached entries (approximate. Useful in tests and metrics).
    pub async fn len(&self) -> u64 {
        self.inner.run_pending_tasks().await;
        self.inner.entry_count()
    }

    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }
}

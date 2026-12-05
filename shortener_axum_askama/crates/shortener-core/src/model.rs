use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

/// A user together with its password hash. Only the auth service ever sees
/// this type, so the hash cannot leak into templates by accident.
#[derive(Clone)]
pub struct UserCredentials {
    pub user: User,
    pub password_hash: String,
}

impl std::fmt::Debug for UserCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserCredentials")
            .field("user", &self.user)
            .field("password_hash", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct NewUser {
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub id: i64,
    pub code: String,
    pub target_url: String,
    pub user_id: i64,
    pub click_count: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl Link {
    pub fn is_expired_at(&self, now: DateTime<Utc>) -> bool {
        self.expires_at.is_some_and(|exp| exp <= now)
    }
}

#[derive(Debug, Clone)]
pub struct NewLink {
    pub code: String,
    pub target_url: String,
    pub user_id: i64,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct NewSession {
    /// SHA-256 hex digest of the cookie token (never the token itself).
    pub token_hash: String,
    pub user_id: i64,
    pub expires_at: Option<DateTime<Utc>>,
}

/// One redirect, recorded asynchronously by the click worker.
#[derive(Debug, Clone)]
pub struct ClickEvent {
    pub link_id: i64,
    pub at: DateTime<Utc>,
    pub referer: Option<String>,
    pub user_agent: Option<String>,
}

/// What the redirect hot-path needs (and what the cache stores).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLink {
    pub link_id: i64,
    pub target_url: String,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct LinkQuery {
    pub search: Option<String>,
    /// 1-based page number.
    pub page: u64,
    pub per_page: u64,
}

#[derive(Debug, Clone)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
}

impl<T> Page<T> {
    pub fn has_more(&self) -> bool {
        self.page * self.per_page < self.total
    }
}

//! Reposistory traits: the boundary between the domain and the data layer.
//!
//! Services only talk to these traits (`Arc<dyn ...>`), which makes them easy
//! to unit-test with in-memory fakes and keeps SeaORM out of the domain.
use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::model::{
    ClickEvent, Link, LinkQuery, NewLink, NewSession, NewUser, Page, User, UserCredentials,
};

pub type RepoResult<T> = Result<T, RepoError>;

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// A UNIQUE constraint failed. The payload says which one.
    #[error("{0}")]
    Conflict(String),
    #[error("storage error: {0}")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, new: NewUser) -> RepoResult<User>;
    async fn find_credentials_by_email(&self, email: &str) -> RepoResult<Option<UserCredentials>>;
    async fn find_by_id(&self, id: i64) -> RepoResult<Option<User>>;
}

#[async_trait]
pub trait LinkRepository: Send + Sync {
    async fn create(&self, new: NewLink) -> RepoResult<Link>;
    async fn find_by_code(&self, code: &str) -> RepoResult<Option<Link>>;
    async fn list_by_user(&self, user_id: i64, query: &LinkQuery) -> RepoResult<Page<Link>>;
    /// Delete the link only if it belongs to `user_id`. Return the deleted
    /// link so callers can invalidate cache
    async fn delete_owned(&self, user_id: i64, link_id: i64) -> RepoResult<Option<Link>>;
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, new: NewSession) -> RepoResult<()>;
    async fn find_user(&self, token_hash: &str, now: DateTime<Utc>) -> RepoResult<Option<User>>;
    async fn delete(&self, token_hash: &str) -> RepoResult<()>;
    async fn delete_expired(&self, now: DateTime<Utc>) -> RepoResult<u64>;
}

#[async_trait]
pub trait ClickRepository: Send + Sync {
    /// Insert the click rows and bump `links.click_count` automatically.
    async fn record_batch(&self, events: &[ClickEvent]) -> RepoResult<()>;
}

#[async_trait]
pub trait HealthProbe: Send + Sync {
    async fn ping(&self) -> RepoResult<()>;
}

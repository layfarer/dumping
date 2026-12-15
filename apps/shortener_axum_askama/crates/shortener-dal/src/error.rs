use sea_orm::{DbErr, SqlErr, sqlx};
use shortener_core::repository::RepoError;

/// Errors raised while opening / migrating the DB
#[derive(Debug, thiserror::Error)]
pub enum DalError {
    #[error("invalid database URL: {0}")]
    Url(#[source] sqlx::Error),
    #[error("could not open database: {0}")]
    Connect(#[source] sqlx::Error),
    #[error("migration failed: {0}")]
    Migration(#[source] DbErr),
}

/// Translates a SeaORM error into the domain's [`RepoError`].
/// Unique-constraint violations become `Conflict`. Everything else is `Storage`
pub(crate) fn map_db_err(err: DbErr) -> RepoError {
    match err.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(msg)) => RepoError::Conflict(msg),
        _ => RepoError::Storage(Box::new(err)),
    }
}

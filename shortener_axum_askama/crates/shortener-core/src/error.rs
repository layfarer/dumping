use crate::repository::RepoError;

pub type CoreResult<T> = Result<T, CoreError>;

/// Errors a use-case can return. The web layer maps each variant to an HTTP
/// status code. Nothjing here knows about HTTP.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// The caller sent something invalid (message is safe to show to users).
    #[error("{0}")]
    Validation(String),
    /// Wrong email / password combination.
    #[error("invalid email or password")]
    InvalidCredentials,
    /// No (valid) sessions.
    #[error("authentication required")]
    Unauthorized,
    #[error("not found")]
    NotFound,
    /// A uniqueness rule was violated (email or alias already taken).
    #[error("{0}")]
    Conflict(String),
    /// The link existed but has expired.
    #[error("the link has expired")]
    Gone,
    /// Anything unexpected (DB down, hashing failure, ...).
    #[error("internal error: {0}")]
    Internal(String),
}

impl CoreError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
}

impl From<RepoError> for CoreError {
    fn from(err: RepoError) -> Self {
        match err {
            RepoError::Conflict(what) => CoreError::Conflict(what),
            RepoError::Storage(e) => CoreError::Internal(e.to_string()),
        }
    }
}

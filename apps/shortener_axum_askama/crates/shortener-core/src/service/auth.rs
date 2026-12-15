use std::sync::Arc;

use chrono::{Duration, Utc};

use crate::{
    CoreError, CoreResult,
    model::{NewSession, NewUser, User},
    password,
    repository::{RepoError, SessionRepository, UserRepository},
    token, validation,
};

/// Registration, login, session handling
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    sessions: Arc<dyn SessionRepository>,
    session_ttl: Duration,
    dummy_hash: String,
}

impl AuthService {
    pub fn new(
        users: Arc<dyn UserRepository>,
        sessions: Arc<dyn SessionRepository>,
        session_ttl: Duration,
    ) -> Self {
        let dummy_hash = password::hash_sync("dummy-password-for-timing")
            .expect("hashing a constant must not fail");
        Self {
            users,
            sessions,
            session_ttl,
            dummy_hash,
        }
    }

    pub fn session_ttl(&self) -> Duration {
        self.session_ttl
    }

    pub async fn register(&self, email: &str, plain_password: &str) -> CoreResult<User> {
        let email = validation::normalize_email(email)?;
        validation::validate_password(plain_password)?;
        let password_hash = password::hash(plain_password.to_owned()).await?;

        match self
            .users
            .create(NewUser {
                email,
                password_hash,
            })
            .await
        {
            Ok(user) => Ok(user),
            Err(RepoError::Conflict(_)) => Err(CoreError::Conflict(
                "an account with this email already exists".into(),
            )),
            Err(e) => Err(e.into()),
        }
    }

    /// Verify credentials and open a session. Return the user and the
    /// **raw token** to put in the cookie (only its hash is stored).
    pub async fn login(&self, email: &str, plain_password: &str) -> CoreResult<(User, String)> {
        let email =
            validation::normalize_email(email).map_err(|_| CoreError::InvalidCredentials)?;
        let creds = self.users.find_credentials_by_email(&email).await?;

        let (hash, user) = match creds {
            Some(c) => (c.password_hash, Some(c.user)),
            None => (self.dummy_hash.clone(), None),
        };
        let ok = password::verify(plain_password.to_owned(), hash).await?;
        let Some(user) = user.filter(|_| ok) else {
            return Err(CoreError::InvalidCredentials);
        };
        let raw_token = self.open_session(&user).await?;
        Ok((user, raw_token))
    }

    /// Open a new session for an already-authenticated user and return the raw cookie token.
    pub async fn open_session(&self, user: &User) -> CoreResult<String> {
        let raw_token = token::generate();
        self.sessions
            .create(NewSession {
                token_hash: token::hash(&raw_token),
                user_id: user.id,
                expires_at: Utc::now() + self.session_ttl,
            })
            .await?;
        Ok(raw_token)
    }

    /// Resolve a cookie token to its user, if the session is valid.
    pub async fn authenticate(&self, raw_token: &str) -> CoreResult<Option<User>> {
        Ok(self
            .sessions
            .find_user(&token::hash(raw_token), Utc::now())
            .await?)
    }

    pub async fn logout(&self, raw_token: &str) -> CoreResult<()> {
        Ok(self.sessions.delete(&token::hash(raw_token)).await?)
    }

    pub async fn purge_expired_sessions(&self) -> CoreResult<u64> {
        Ok(self.sessions.delete_expired(Utc::now()).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::fakes::{MemSessions, MemUsers};

    fn service(ttl: Duration) -> AuthService {
        AuthService::new(
            Arc::new(MemUsers::default()),
            Arc::new(MemSessions::default()),
            ttl,
        )
    }

    #[tokio::test]
    async fn register_login_authenticate_logout() {
        let auth = service(Duration::hours(1));
        let user = auth
            .register("Alice@Example.com", "hunter2hunter2")
            .await
            .unwrap();
        assert_eq!(user.email, "alice@example.com");

        let (logged_in, token) = auth
            .login("alice@example.com", "hunter2hunter2")
            .await
            .unwrap();
        assert_eq!(logged_in.id, user.id);

        assert_eq!(
            auth.authenticate(&token).await.unwrap().unwrap().id,
            user.id
        );
        auth.logout(&token).await.unwrap();
        assert!(auth.authenticate(&token).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn duplicate_email_conflicts() {
        let auth = service(Duration::hours(1));
        auth.register("a@b.co", "password123").await.unwrap();
        let err = auth.register("A@B.co", "password123").await.unwrap_err();
        assert!(matches!(err, CoreError::Conflict(_)));
    }

    #[tokio::test]
    async fn wrong_password_and_unknown_user_look_identical() {
        let auth = service(Duration::hours(1));
        auth.register("a@b.co", "password123").await.unwrap();
        let wrong = auth.login("a@b.co", "nope-nope-nope").await.unwrap_err();
        let unknown = auth.login("zzz@b.co", "password123").await.unwrap_err();
        assert!(matches!(wrong, CoreError::InvalidCredentials));
        assert!(matches!(unknown, CoreError::InvalidCredentials));
    }

    #[tokio::test]
    async fn expired_sessions_are_rejected_and_purged() {
        let auth = service(Duration::seconds(-5));
        auth.register("a@b.co", "password123").await.unwrap();
        let (_, token) = auth.login("a@b.co", "password123").await.unwrap();
        assert!(auth.authenticate(&token).await.unwrap().is_none());
        assert_eq!(auth.purge_expired_sessions().await.unwrap(), 1);
    }

    #[tokio::test]
    async fn weak_input_is_rejected() {
        let auth = service(Duration::hours(1));
        assert!(matches!(
            auth.register("bad", "password123").await,
            Err(CoreError::Validation(_))
        ));
        assert!(matches!(
            auth.register("a@b.co", "short").await,
            Err(CoreError::Validation(_))
        ));
    }
}

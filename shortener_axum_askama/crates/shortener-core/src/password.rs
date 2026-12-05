//! Password hashing with Argon2id.
//!
//! Hashing is deliberately expensive (tens of ms), so the async wrappers run it
//! on tokio's blocking thread-pool instead of stalling the async executor.
use argon2::{
    Argon2,
    password_hash::{self, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::{CoreError, CoreResult};

pub fn hash_sync(password: &str) -> CoreResult<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| CoreError::Internal(format!("password hashing failed: {e}")))
}

pub fn verify_sync(password: &str, stored_hash: &str) -> bool {
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub async fn hash(password: String) -> CoreResult<String> {
    tokio::task::spawn_blocking(move || hash_sync(&password))
        .await
        .map_err(|e| CoreError::Internal(format!("hash task failed: {e}")))?
}

pub async fn verify(password: String, stored_hash: String) -> CoreResult<bool> {
    tokio::task::spawn_blocking(move || verify_sync(&password, &stored_hash))
        .await
        .map_err(|e| CoreError::Internal(format!("verify task failed: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_then_verify() {
        let h = hash_sync("correct horse battery staple").unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(verify_sync("correct horse battery staple", &h));
        assert!(!verify_sync("wrong", &h));
    }

    #[test]
    fn same_password_gets_different_salts() {
        assert_ne!(
            hash_sync("password123").unwrap(),
            hash_sync("password123").unwrap()
        );
    }

    #[test]
    fn garbage_hash_never_verifies() {
        assert!(!verify_sync("x", "not-a-phc-string"));
    }

    #[tokio::test]
    async fn async_wrappers_work() {
        let h = hash("s3cret-pass".into()).await.unwrap();
        assert!(verify("s3cret-pass".into(), h.clone()).await.unwrap());
        assert!(!verify("nope".into(), h).await.unwrap());
    }
}

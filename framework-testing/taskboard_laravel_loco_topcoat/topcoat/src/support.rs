use std::time::{SystemTime, UNIX_EPOCH};

use argon2::{
    Argon2,
    password_hash::rand_core::OsRng,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use topcoat::{
    Result,
    context::{Cx, context},
    router::{
        content::websocket::close_code::AWAY,
        error::{RouterErrorExt, internal_server_error},
    },
    session::{self, TokenHash},
};

use crate::domain::{AuthSession, User};

pub fn database(cx: &Cx) -> toasty::Db {
    context::<toasty::Db>(cx).clone()
}

pub fn internal(e: impl std::fmt::Display) -> topcoat::Error {
    internal_server_error(std::io::Error::other(e.to_string())).into()
}

pub fn unix_secs(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn token_key(hash: &TokenHash) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn hash_password(password: String) -> Result<String> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(internal)?
    .map_err(internal)
}

pub async fn verify_password(password: String, hash: String) -> Result<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&hash).map_err(|e| e.to_string())?;
        Ok::<_, String>(
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok(),
        )
    })
    .await
    .map_err(internal)?
    .map_err(internal)
}

pub async fn current_user(cx: &Cx) -> Result<Option<User>> {
    let Some(hash) = session::token_hash(cx).await? else {
        return Ok(None);
    };
    let mut db = database(cx);

    let key = token_key(&hash);
    let Some(record) = AuthSession::filter_by_token_hash(key.as_str())
        .first()
        .exec(&mut db)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    if record.expires_at <= unix_secs(SystemTime::now()) {
        return Ok(None);
    }

    User::filter_by_id(record.user_id)
        .first()
        .exec(&mut db)
        .await
        .map_err(internal)
}

pub async fn require_user(cx: &Cx) -> Result<User> {
    let user = current_user(cx).await?.ok_or_unauthorized()?;
    Ok(user)
}

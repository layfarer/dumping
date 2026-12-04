use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: laravel::hash::Password,
}

/// Session Login. The guard rotates the session id and stores the user id in it.
pub async fn login(auth: Auth<User>, Valid(input): Valid<Login>) -> laravel::Result<Json<serde_json::Value>> {
    if auth.attempt(&input.email, &input.password).await.is_err() {
        return Err(laravel::abort(401));
    }
    Ok(Json(json!({"ok": true })))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<serde_json::Value>> {
    auth.logout().await?;
    Ok(Json(json!({ "ok": true })))
}

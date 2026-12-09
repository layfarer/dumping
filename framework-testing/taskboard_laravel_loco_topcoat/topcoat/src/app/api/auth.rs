//! POST /api/auth/register, /api/auth/login, /api/auth/logout

use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Json,
        error::{bad_request, unauthorized},
        route,
    },
    session,
};

use crate::{
    domain::{AuthSession, User},
    support::{database, hash_password, internal, token_key, unix_secs, verify_password},
};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct UserDto {
    id: u64,
    email: String,
}

// Each inline module is one URL segment: `auth` -> /auth, `register` -> /register

mod register {
    use super::*;

    #[route(POST)]
    async fn register(cx: &Cx, Json(input): Json<Credentials>) -> Result<Json<UserDto>> {
        let email = input.email.trim().to_lowercase();
        if !email.contains('@') {
            return Err(bad_request("email is invalid").into());
        }
        if input.password.len() < 8 {
            return Err(bad_request("password must be at least 8 characters").into());
        }

        let mut db = database(cx);
        let taken = User::filter_by_email(email.as_str())
            .first()
            .exec(&mut db)
            .await
            .map_err(internal)?
            .is_some();
        if taken {
            return Err(bad_request("email is already registered").into());
        }

        let password_hash = hash_password(input.password).await?;
        let user = toasty::create!(User {
            email,
            password_hash
        })
        .exec(&mut db)
        .await
        .map_err(internal)?;

        Ok(Json(UserDto {
            id: user.id,
            email: user.email,
        }))
    }
}

mod login {
    use super::*;

    #[route(POST)]
    async fn login(cx: &Cx, Json(input): Json<Credentials>) -> Result<Json<UserDto>> {
        let mut db = database(cx);
        let email = input.email.trim().to_lowercase();

        let user = User::filter_by_email(email.as_str())
            .first()
            .exec(&mut db)
            .await
            .map_err(internal)?;
        let Some(user) = user else {
            return Err(unauthorized().into());
        };
        if !verify_password(input.password, user.password_hash.clone()).await? {
            return Err(unauthorized().into());
        }

        // Topcoat mints the token and set the cookie. WE persist the record
        let session = session::start(cx).await?;
        toasty::create!(AuthSession {
            token_hash: token_key(&session.token_hash),
            user_id: user.id,
            expires_at: unix_secs(session.expires_at)
        })
        .exec(&mut db)
        .await
        .map_err(internal)?;

        Ok(Json(UserDto {
            id: user.id,
            email: user.email,
        }))
    }
}

mod logout {
    use super::*;

    #[route(POST)]
    async fn logout(cx: &Cx) -> Result<&'static str> {
        if let Some(hash) = session::stop(cx).await? {
            let mut db = database(cx);
            AuthSession::delete_by_token_hash(&mut db, token_key(&hash))
                .await
                .map_err(internal)?;
        }

        Ok("loggod out")
    }
}


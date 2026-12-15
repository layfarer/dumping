//! Register / login / logout
use axum::{
    Form,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;
use shortener_core::CoreError;

use crate::{
    auth::{MaybeUser, SESSION_COOKIE, clear_cookie, session_cookie},
    controllers::{pages::to_dashboard, render},
    error::AppError,
    forms::CredentialsForm,
    state::AppState,
    views::{LoginPage, RegisterPage},
};

pub async fn register_page(MaybeUser(user): MaybeUser) -> Result<Response, AppError> {
    if user.is_some() {
        return Ok(to_dashboard());
    }
    Ok(render(RegisterPage {
        user_email: None,
        email: String::new(),
        error: None,
    })?
    .into_response())
}

pub async fn register_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<CredentialsForm>,
) -> Result<Response, AppError> {
    let user = match state.auth.register(&form.email, &form.password).await {
        Ok(user) => user,
        Err(err @ (CoreError::Validation(_) | CoreError::Conflict(_))) => {
            let page = RegisterPage {
                user_email: None,
                email: form.email,
                error: Some(err.to_string()),
            };
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, render(page)?).into_response());
        }
        Err(other) => return Err(other.into()),
    };
    let token = state.auth.open_session(&user).await?;
    let cookie = session_cookie(
        token,
        state.auth.session_ttl().num_seconds(),
        state.config.cookie_secure,
    );
    Ok((jar.add(cookie), Redirect::to("/dashboard")).into_response())
}

pub async fn login_page(MaybeUser(user): MaybeUser) -> Result<Response, AppError> {
    if user.is_some() {
        return Ok(to_dashboard());
    }
    Ok(render(LoginPage {
        user_email: None,
        email: String::new(),
        error: None,
    })?
    .into_response())
}

pub async fn login_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<CredentialsForm>,
) -> Result<Response, AppError> {
    match state.auth.login(&form.email, &form.password).await {
        Ok((_user, token)) => {
            let cookie = session_cookie(
                token,
                state.auth.session_ttl().num_seconds(),
                state.config.cookie_secure,
            );
            Ok((jar.add(cookie), Redirect::to("/dashboard")).into_response())
        }
        Err(err @ CoreError::InvalidCredentials) => {
            let page = LoginPage {
                user_email: None,
                email: form.email,
                error: Some(err.to_string()),
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, render(page)?).into_response())
        }
        Err(other) => Err(other.into()),
    }
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> Result<Response, AppError> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        state.auth.logout(cookie.value()).await?;
    }
    Ok((jar.remove(clear_cookie()), Redirect::to("/")).into_response())
}

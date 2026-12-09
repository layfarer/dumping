use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use auth_core::api::users::get::get_by_unique_id as get_by_unique_id_core;
use auth_dal::users::transactions::get::GetByUniqueId;
use auth_kernel::user_session::transactions::get::GetUserSession;
use glue::{errors::NanoServiceError, token::HeaderToken};

use crate::api::AppState;

pub async fn get_me<
    T: GetByUniqueId + Send + Sync + 'static,
    X: GetUserSession + Send + Sync + 'static,
>(
    State(state): State<AppState<T, X>>,
    token: HeaderToken,
) -> Result<impl IntoResponse, NanoServiceError> {
    state
        .user_session
        .get_user_session(&token.unique_id, &token.session_id)
        .await?;
    let user = get_by_unique_id_core::<T>(&state.store, &token.unique_id).await?;
    Ok((StatusCode::OK, Json(user)))
}

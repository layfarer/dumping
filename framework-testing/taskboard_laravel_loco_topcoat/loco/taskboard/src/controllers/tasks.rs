#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unnecessary_struct_initialization)]
#![allow(clippy::unused_async)]
use axum::http::StatusCode;
use loco_rs::controller::extractor::auth;
use loco_rs::prelude::*;
use serde::Deserialize;
use validator::Validate;

use crate::models::{_entities::tasks::Model as Task, users};
use crate::workers::task_completed::{Worker as TaskCompletedWorker, WorkerArgs};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateTask {
    #[validate(length(min = 1, max = 120, message = "title must be 1 to 120 characters"))]
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PatchTask {
    #[validate(length(min = 1, max = 120, message = "title must be 1 to 120 characters"))]
    pub title: Option<String>,
    pub description: Option<String>,
}

async fn list(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let tasks = Task::list_for_user(&ctx.db, auth.user.id).await?;
    format::json(tasks)
}

async fn create(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    JsonValidateWithMessage(params): JsonValidateWithMessage<CreateTask>,
) -> Result<Response> {
    let task =
        Task::create_for_user(&ctx.db, auth.user.id, params.title, params.description).await?;
    Ok((StatusCode::CREATED, format::json(task)).into_response())
}

async fn show(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(id): Path<i64>,
) -> Result<Response> {
    let task = Task::find_owned(&ctx.db, auth.user.id, id).await?;
    format::json(task)
}

async fn update(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(id): Path<i64>,
    JsonValidateWithMessage(params): JsonValidateWithMessage<PatchTask>,
) -> Result<Response> {
    let task = Task::find_owned(&ctx.db, auth.user.id, id).await?;
    let task = task
        .update_details(&ctx.db, params.title, params.description)
        .await?;
    format::json(task)
}

async fn complete(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(id): Path<i64>,
) -> Result<Response> {
    let task = Task::find_owned(&ctx.db, auth.user.id, id).await?;
    let (task, changed) = task.completed(&ctx.db).await?;
    if changed {
        TaskCompletedWorker::perform_later(
            &ctx,
            WorkerArgs {
                task_id: task.id,
                user_id: task.user_id,
            },
        )
        .await?;
    }
    format::json(task)
}

async fn remove(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(id): Path<i64>,
) -> Result<Response> {
    let task = Task::find_owned(&ctx.db, auth.user.id, id).await?;
    task.delete(&ctx.db).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/tasks")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(show))
        .add("/{id}", patch(update))
        .add("/{id}", delete(remove))
        .add("/{id}/completed", post(complete))
}

use laravel::auth::Authenticated;
use laravel::http::StatusCode;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::jobs::NotifyTaskCompleted;
use crate::models::{Task, TaskPolicy, TaskStatus, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct StoreTask {
    #[validate(required, max_length(120))]
    pub title: String,
    pub description: Option<String>,
}

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct UpdateTask {
    #[validate(required, max_length(120))]
    pub title: Sometimes<String>,
    pub description: Sometimes<Option<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Task>>> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id.desc())
        .get()
        .await?;
    Ok(Json(tasks))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTask>,
) -> laravel::Result<(StatusCode, Json<Task>)> {
    let task = create!(Task {
        user_id: user.id,
        ..input
    })
    .await?;
    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    task: Task,
) -> laravel::Result<Json<Task>> {
    user.authorize(TaskPolicy::manage, &task).await?;
    Ok(Json(task))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
    Valid(input): Valid<UpdateTask>,
) -> laravel::Result<Json<Task>> {
    user.authorize(TaskPolicy::manage, &task).await?;
    update!(task { ..input }).await?;
    Ok(Json(task))
}

pub async fn complete(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
) -> laravel::Result<Json<Task>> {
    user.authorize(TaskPolicy::manage, &task).await?;
    if task.status != TaskStatus::Done {
        update!(task {
            status: TaskStatus::Done,
        })
        .await?;
        NotifyTaskCompleted { task: task.clone() }
            .dispatch()
            .await?;
    }
    Ok(Json(task))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    task: Task,
) -> laravel::Result<StatusCode> {
    user.authorize(TaskPolicy::manage, &task).await?;
    task.delete().await?;
    Ok(StatusCode::NO_CONTENT)
}

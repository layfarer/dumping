//! /api/tasks                  GET (list), POST (create)
//! /api/tasks/{id}             GET, PATCH, DELETE
//! /api/tasks/{id}/complete    POST

use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, error::bad_request, route},
};

use crate::{
    domain::{self, Task},
    support::{database, internal, require_user},
};

#[derive(Serialize)]
struct TaskDto {
    id: u64,
    title: String,
    description: Option<String>,
    status: String,
}

impl From<Task> for TaskDto {
    fn from(t: Task) -> Self {
        Self {
            id: t.id,
            title: t.title,
            description: t.description,
            status: t.status,
        }
    }
}

#[derive(Deserialize)]
struct NewTask {
    title: String,
    description: Option<String>,
}

#[derive(Deserialize)]
struct UpdateTask {
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
}

// Handlers directly in this module serve /api/tasks
#[route(GET)]
async fn list(cx: &Cx) -> Result<Json<Vec<TaskDto>>> {
    let user = require_user(cx).await?;
    let mut db = database(cx);
    let tasks = Task::filter_by_user_id(user.id)
        .exec(&mut db)
        .await
        .map_err(internal)?;
    Ok(Json(tasks.into_iter().map(TaskDto::from).collect()))
}

#[route(POST)]
async fn create(cx: &Cx, Json(input): Json<NewTask>) -> Result<Json<TaskDto>> {
    let user = require_user(cx).await?;
    let title = domain::validate_title(&input.title).map_err(bad_request)?;

    let mut db = database(cx);
    let task = toasty::create!(in user.tasks() {
        title,
        description: input.description,
        status: domain::TODO,
    })
    .exec(&mut db)
    .await
    .map_err(internal)?;

    Ok(Json(task.into()))
}

// A module named after the parameter is the `{id}` segment.
mod id {
    use super::*;
    use topcoat::router::module_param;

    module_param!(id: u64 else bad_request);

    async fn owned_task(cx: &Cx) -> Result<Task> {
        use topcoat::router::error::RouterErrorExt;

        let user = require_user(cx).await?;
        let task_id = *id(cx)?;
        let mut db = database(cx);
        let task = Task::filter_by_id(task_id)
            .filter(Task::fields().user_id().eq(user.id))
            .first()
            .exec(&mut db)
            .await
            .map_err(internal)?
            .ok_or_not_found()?;

        Ok(task)
    }

    async fn apply_status(cx: &Cx, task: &mut Task, status: &'static str) -> Result<()> {
        let mut db = database(cx);
        let just_completed = domain::set_status(&mut db, task, status)
            .await
            .map_err(internal)?;
        if just_completed {
            tokio::spawn(domain::task_completed(db, task.user_id));
        }

        Ok(())
    }

    #[route(GET)]
    async fn show(cx: &Cx) -> Result<Json<TaskDto>> {
        Ok(Json(owned_task(cx).await?.into()))
    }

    #[route(PATCH)]
    async fn update(cx: &Cx, Json(input): Json<UpdateTask>) -> Result<Json<TaskDto>> {
        let mut task = owned_task(cx).await?;

        let title = input
            .title
            .as_deref()
            .map(domain::validate_title)
            .transpose()
            .map_err(bad_request)?;
        let status = input
            .status
            .as_deref()
            .map(domain::validate_status)
            .transpose()
            .map_err(bad_request)?;

        let mut db = database(cx);
        let mut changes = task.update();
        let mut dirty = false;
        if let Some(title) = title {
            changes = changes.title(title);
            dirty = true;
        }
        if let Some(description) = input.description {
            changes = changes.description(description);
            dirty = true;
        }
        // Toasty panics on an UPDATE with nothing to set, so only run it when something changed.
        if dirty {
            changes.exec(&mut db).await.map_err(internal)?;
        }

        if let Some(status) = status {
            apply_status(cx, &mut task, status).await?;
        }

        Ok(Json(task.into()))
    }

    #[route(DELETE)]
    async fn destroy(cx: &Cx) -> Result<&'static str> {
        let task = owned_task(cx).await?;
        let mut db = database(cx);
        task.delete().exec(&mut db).await.map_err(internal)?;
        Ok("deleted")
    }

    // /api/tasks/{id}/complete
    mod complete {
        #[topcoat::router::route(POST)]
        async fn complete(
            cx: &topcoat::context::Cx,
        ) -> topcoat::Result<super::Json<super::TaskDto>> {
            let mut task = super::owned_task(cx).await?;
            super::apply_status(cx, &mut task, crate::domain::DONE).await?;
            Ok(super::Json(task.into()))
        }
    }
}

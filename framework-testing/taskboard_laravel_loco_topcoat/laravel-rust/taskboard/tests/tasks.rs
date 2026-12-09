use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

use app::jobs::NotifyTaskCompleted;
use app::models::{Task, TaskStatus, User};

#[laravel::test]
async fn owner_can_create_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .json(json!({ "title": "Write report" }))
        .await
        .assert_created()
        .assert_json_path("title", "Write report")
        .assert_json_path("status", "todo");

    Ok(())
}

#[laravel::test]
async fn invalid_payload_returns_422(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .json(json!({ "title": "" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn completing_a_task_dispatches_the_job_once(app: Application) -> laravel::Result<()> {
    // Bind the fake. Writing `let _ = ...` would drop it immediately.
    let queues = queue::fake();
    let user = User::factory().create().await?;
    let task = create!(Task {
        user_id: user.id,
        title: "Ship it".to_string(),
    })
    .await?;

    for _ in 0..2 {
        app.post(format!("/tasks/{}/complete", task.id))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_json_path("status", "done");
    }

    queues.assert_pushed::<NotifyTaskCompleted>();

    let reloaded = Task::find(task.id).await?.expect("task still exists");
    assert_eq!(reloaded.status, TaskStatus::Done);

    Ok(())
}

#[laravel::test]
async fn other_users_are_forbidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "Private".to_string(),
    })
    .await?;

    app.get(format!("/tasks/{}", task.id))
        .acting_as(&intruder)
        .await
        .assert_forbidden();

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&intruder)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn missing_task_returns_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/tasks/9999")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}


use axum::http::{HeaderName, HeaderValue};
use loco_rs::testing::prelude::*;
use serde_json::{Value, json};
use serial_test::serial;
use taskboard::app::App;

/// Registers a user through the built-in auth suite and returns a JWT.
macro_rules! sign_up_and_login {
    ($request:expr, $email:expr) => {{
        let email: &str = $email;
        let res = $request
            .post("/api/auth/register")
            .json(&json!({ "name": "Tester", "email": email, "password": "12341234" }))
            .await;
        assert_eq!(res.status_code(), 200);

        let res = $request
            .post("/api/auth/login")
            .json(&json!({ "email": email, "password": "12341234" }))
            .await;
        assert_eq!(res.status_code(), 200);

        let body: Value = res.json();
        body["token"]
            .as_str()
            .expect("login must return a token")
            .to_owned()
    }};
}

fn bearer(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).expect("valid header value"),
    )
}

#[tokio::test]
#[serial]
async fn anonymous_requests_are_rejected() {
    request_with_create_db::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/api/tasks").await;
        assert_eq!(res.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn invalid_payload_returns_structured_errors() {
    request_with_create_db::<App, _, _>(|request, _ctx| async move {
        let token = sign_up_and_login!(request, "validation@loco.rs");
        let (k, v) = bearer(&token);

        let res = request
            .post("/api/tasks")
            .add_header(k, v)
            .json(&json!({ "title": "" }))
            .await;
        assert_eq!(res.status_code(), 400);

        let body: Value = res.json();
        assert!(body["errors"]["title"].is_array());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn owner_can_run_the_full_task_lifecycle() {
    request_with_create_db::<App, _, _>(|request, _ctx| async move {
        let token = sign_up_and_login!(request, "owner@loco.rs");
        let (k, v) = bearer(&token);

        let res = request
            .post("/api/tasks")
            .add_header(k.clone(), v.clone())
            .json(&json!({ "title": "Write report" }))
            .await;
        assert_eq!(res.status_code(), 201);
        let task: Value = res.json();
        assert_eq!(task["status"], "todo");
        let id = task["id"].as_i64().expect("id is a number");

        let res = request
            .patch(&format!("/api/tasks/{id}"))
            .add_header(k.clone(), v.clone())
            .json(&json!({ "title": "Write final report" }))
            .await;
        assert_eq!(res.status_code(), 200);

        // Completing twice must be safe, and the worker runs inline in the test env.
        for _ in 0..2 {
            let res = request
                .post(&format!("/api/tasks/{id}/complete"))
                .add_header(k.clone(), v.clone())
                .await;
            assert_eq!(res.status_code(), 200);
            let task: Value = res.json();
            assert_eq!(task["status"], "done");
            assert_eq!(task["title"], "Write final report");
        }

        let res = request
            .get("/api/tasks")
            .add_header(k.clone(), v.clone())
            .await;
        let tasks: Value = res.json();
        assert_eq!(tasks.as_array().map(Vec::len), Some(1));

        let res = request
            .delete(&format!("/api/tasks/{id}"))
            .add_header(k.clone(), v.clone())
            .await;
        assert_eq!(res.status_code(), 204);

        let res = request
            .get(&format!("/api/tasks/{id}"))
            .add_header(k, v)
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn other_users_cannot_see_my_tasks() {
    request_with_create_db::<App, _, _>(|request, _ctx| async move {
        let alice = sign_up_and_login!(request, "alice@loco.rs");
        let bob = sign_up_and_login!(request, "bob@loco.rs");
        let (ak, av) = bearer(&alice);
        let (bk, bv) = bearer(&bob);

        let res = request
            .post("/api/tasks")
            .add_header(ak, av)
            .json(&json!({ "title": "Private" }))
            .await;
        let id = res.json::<Value>()["id"].as_i64().expect("id is a number");

        let res = request
            .get(&format!("/api/tasks/{id}"))
            .add_header(bk.clone(), bv.clone())
            .await;
        assert_eq!(res.status_code(), 404);

        let res = request.get("/api/tasks").add_header(bk, bv).await;
        assert_eq!(res.json::<Value>().as_array().map(Vec::len), Some(0));
    })
    .await;
}


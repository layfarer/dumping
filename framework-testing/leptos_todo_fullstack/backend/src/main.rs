use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
struct AppState {
    db: PgPool,
}

#[derive(Debug, Serialize, FromRow)]
struct Todo {
    id: i64,
    title: String,
    completed: bool,
}

#[derive(Debug, Deserialize)]
struct CreateTodo {
    title: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL")?;
    let addr = std::env::var("BACKEND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

    let db = PgPool::connect(&db_url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;

    let state = AppState { db };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/api/todos", get(list_todos).post(create_todo))
        .route("/api/todos/{id}", patch(toggle_todo).delete(delete_todo))
        .with_state(state)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("API listening on http://{addr}");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn list_todos(
    State(state): State<AppState>,
) -> Result<Json<Vec<Todo>>, (StatusCode, String)> {
    let todos =
        sqlx::query_as::<_, Todo>("SELECT id, title, completed from todos ORDER BY id DESC")
            .fetch_all(&state.db)
            .await
            .map_err(internal_error)?;

    Ok(Json(todos))
}

async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), (StatusCode, String)> {
    let title = payload.title.trim();

    if title.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "title cannot be empty".into()));
    }

    let todo = sqlx::query_as::<_, Todo>(
        "INSERT INTO todos (title) VALUES ($1) RETURNING id, title, completed",
    )
    .bind(title)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;

    Ok((StatusCode::CREATED, Json(todo)))
}

async fn toggle_todo(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Todo>, (StatusCode, String)> {
    let todo = sqlx::query_as::<_, Todo>(
        "UPDATE todos SET completed = NOT completed WHERE id = $1 \
         RETURNING id, title, completed",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or((StatusCode::NOT_FOUND, "todo not found".into()))?;

    Ok(Json(todo))
}

async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let result = sqlx::query("DELETE FROM todos WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "todo not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}

fn internal_error(error: sqlx::Error) -> (StatusCode, String) {
    eprintln!("database error: {error}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal server error".into(),
    )
}

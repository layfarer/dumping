use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use serde_json::{Value, json};

use crate::store::{EmbeddedStore, NoteStore};

type Db = Arc<EmbeddedStore>;

pub async fn run(addr: &str, db_path: &str) {
    let db = Arc::new(EmbeddedStore::open(db_path).expect("cannot open db"));
    let app = Router::new()
        .route("/notes", post(add))
        .route("/notes/{id}", get(get_note))
        .route("/count", get(count))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("sqlite server (owns {db_path}) on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}

async fn add(State(db): State<Db>, Json(body): Json<Value>) -> Result<Json<Value>, StatusCode> {
    let text = body["text"].as_str().ok_or(StatusCode::BAD_REQUEST)?;
    let id = db
        .add(text)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "id": id })))
}

async fn get_note(State(db): State<Db>, Path(id): Path<i64>) -> Result<Json<Value>, StatusCode> {
    match db.get(id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? {
        Some(text) => Ok(Json(json!({ "id": id, "text": text }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn count(State(db): State<Db>) -> Result<Json<Value>, StatusCode> {
    let n = db.count().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "count": n })))
}

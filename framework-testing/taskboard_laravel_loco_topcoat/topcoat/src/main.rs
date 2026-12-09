mod app;
mod domain;
mod support;

use std::path::Path;

const DB_FILE: &str = "taskboard.db";

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let fresh = !Path::new(DB_FILE).exists();
    if fresh {
        std::fs::File::create(DB_FILE).expect("create sqlite file");
    }

    let db = toasty::Db::builder()
        .models(toasty::models!(crate::*))
        .connect(&format!("sqlite:{DB_FILE}"))
        .await
        .expect("connect to database");
    if fresh {
        db.push_schema().await.expect("create tables");
    }

    topcoat::start(app::router(db)).await.expect("server");
}

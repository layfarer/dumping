use toasty::Db;

pub const TODO: &str = "todo";
pub const DOING: &str = "doing";
pub const DONE: &str = "done";

#[derive(Debug, toasty::Model)]
pub struct User {
    #[key]
    #[auto]
    pub id: u64,

    #[unique]
    pub email: String,

    pub password_hash: String,

    #[has_many]
    pub tasks: toasty::Deferred<Vec<Task>>,
}

#[derive(Debug, toasty::Model)]
pub struct Task {
    #[key]
    #[auto]
    pub id: u64,

    #[index]
    pub user_id: u64,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<User>,

    pub title: String,
    pub description: Option<String>,
    pub status: String,
}

#[derive(Debug, toasty::Model)]
pub struct AuthSession {
    #[key]
    pub token_hash: String,

    #[index]
    pub user_id: u64,

    pub expires_at: i64,
}

// ---- Validation (Topcoat has no validation layer yet, so it is plain Rust) ----------------

pub fn validate_title(raw: &str) -> Result<String, &'static str> {
    let title = raw.trim();
    if title.is_empty() {
        Err("title is required")
    } else if title.chars().count() > 120 {
        Err("title must be at most 120 characters")
    } else {
        Ok(title.to_owned())
    }
}

pub fn validate_status(raw: &str) -> Result<&'static str, &'static str> {
    match raw {
        "todo" => Ok(TODO),
        "doing" => Ok(DOING),
        "done" => Ok(DONE),
        _ => Err("status must be one of: todo, doing, done"),
    }
}

// ---- Business rules ----------------

pub async fn set_status(db: &mut Db, task: &mut Task, new: &'static str) -> toasty::Result<bool> {
    let just_completed = task.status != DONE && new == DONE;
    if task.status != new {
        task.update().status(new).exec(db).await?;
    }
    Ok(just_completed)
}

pub async fn done_count(db: &mut Db, user_id: u64) -> toasty::Result<usize> {
    let done = Task::filter_by_user_id(user_id)
        .filter(Task::fields().status().eq(DONE))
        .exec(db)
        .await?;
    Ok(done.len())
}

/// The "background job": log how many tasks the user has finished.
/// Topcoat has no job system yet (it is on the roadmap), so callers `tokio::spawn` this.
pub async fn task_completed(mut db: Db, user_id: u64) {
    match done_count(&mut db, user_id).await {
        Ok(n) => tracing::info!(
            user_id,
            done = n,
            "task_completed: user has {n} done task(s)"
        ),
        Err(e) => tracing::error!(user_id, error = %e, "task_completed failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn test_db() -> Db {
        let db = Db::builder()
            .models(toasty::models!(crate::*))
            .connect("sqlite:memory:")
            .await
            .unwrap();
        db.push_schema().await.unwrap();
        db
    }

    #[test]
    fn title_rules() {
        assert!(validate_title("   ").is_err());
        assert!(validate_title(&"x".repeat(121)).is_err());
        assert_eq!(validate_title("   ship it    ").unwrap(), "ship it");
        assert!(validate_title(&"y".repeat(120)).is_ok());
    }

    #[tokio::test]
    async fn job_runs_once_per_completion() {
        let mut db = test_db().await;
        let user = toasty::create!(User {
            email: "a@example.com",
            password_hash: "x"
        })
        .exec(&mut db)
        .await
        .unwrap();

        let mut task = toasty::create!(in user.tasks() { title: "write tests", status: TODO })
            .exec(&mut db)
            .await
            .unwrap();

        assert!(set_status(&mut db, &mut task, DONE).await.unwrap());
        assert!(!set_status(&mut db, &mut task, DONE).await.unwrap());
        assert_eq!(done_count(&mut db, user.id).await.unwrap(), 1);
    }
}

use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    Doing,
    Done,
}

#[model]
pub struct Task {
    pub id: i64,
    pub user_id: u64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub status: TaskStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn manage(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny("You can only manage your own tasks.")
        }
    }
}

//! Domain layer for tasks (fat model, slim controller).
//!
//! The generated entity lives in `models/_entities/tasks.rs` and the generated
//! extension point is `models/tasks.rs`. All domain logic lives here instead, so
//! controllers and workers never build queries themselves.

use loco_rs::model::{ModelError, ModelResult};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};

use crate::models::_entities::tasks::{ActiveModel, Column, Entity, Model};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    Doing,
    Done,
}

impl TaskStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Done => "done",
        }
    }
}

impl TryFrom<&str> for TaskStatus {
    type Error = ModelError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "todo" => Ok(Self::Todo),
            "doing" => Ok(Self::Doing),
            "done" => Ok(Self::Done),
            other => Err(ModelError::Message(format!("unknown task status: {other}"))),
        }
    }
}

impl Model {
    pub async fn list_for_user(db: &DatabaseConnection, user_id: i64) -> ModelResult<Vec<Self>> {
        let tasks = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .order_by_desc(Column::Id)
            .all(db)
            .await?;
        Ok(tasks)
    }

    pub async fn find_owned(db: &DatabaseConnection, user_id: i64, id: i64) -> ModelResult<Self> {
        Entity::find_by_id(id)
            .filter(Column::UserId.eq(user_id))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    pub async fn create_for_user(
        db: &DatabaseConnection,
        user_id: i64,
        title: String,
        description: Option<String>,
    ) -> ModelResult<Self> {
        let task = ActiveModel {
            user_id: Set(user_id),
            title: Set(title),
            description: Set(description),
            status: Set(TaskStatus::Todo.as_str().to_owned()),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(task)
    }

    pub async fn update_details(
        self,
        db: &DatabaseConnection,
        title: Option<String>,
        description: Option<String>,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(title) = title {
            active.title = Set(title);
        }
        if let Some(desc) = description {
            active.description = Set(Some(desc));
        }
        Ok(active.update(db).await?)
    }

    pub async fn completed(self, db: &DatabaseConnection) -> ModelResult<(Self, bool)> {
        if self.status == TaskStatus::Done.as_str() {
            return Ok((self, false));
        }
        let mut active = self.into_active_model();
        active.status = Set(TaskStatus::Done.as_str().to_owned());
        Ok((active.update(db).await?, true))
    }

    pub async fn count_done_for_user(db: &DatabaseConnection, user_id: i64) -> ModelResult<u64> {
        let done = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Status.eq(TaskStatus::Done.as_str()))
            .count(db)
            .await?;
        Ok(done)
    }
}

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use entity::{sessions, users};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use shortener_core::{
    model::{NewSession, User},
    repository::{RepoResult, SessionRepository},
};

use crate::{error::map_db_err, mapping::to_user};

pub struct SeaSessionRepository {
    conn: DatabaseConnection,
}

impl SeaSessionRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl SessionRepository for SeaSessionRepository {
    async fn create(&self, new: NewSession) -> RepoResult<()> {
        sessions::ActiveModel {
            id: Set(new.token_hash),
            user_id: Set(new.user_id),
            created_at: Set(Utc::now().into()),
            expires_at: Set(new.expires_at.into()),
        }
        .insert(&self.conn)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn find_user(&self, token_hash: &str, now: DateTime<Utc>) -> RepoResult<Option<User>> {
        let row = sessions::Entity::find_by_id(token_hash.to_owned())
            .filter(sessions::Column::ExpiresAt.gt(now))
            .find_also_related(users::Entity)
            .one(&self.conn)
            .await
            .map_err(map_db_err)?;
        Ok(row.and_then(|(_, user)| user).map(to_user))
    }

    async fn delete(&self, token_hash: &str) -> RepoResult<()> {
        sessions::Entity::delete_by_id(token_hash.to_owned())
            .exec(&self.conn)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    async fn delete_expired(&self, now: DateTime<Utc>) -> RepoResult<u64> {
        let res = sessions::Entity::delete_many()
            .filter(sessions::Column::ExpiresAt.lte(now))
            .exec(&self.conn)
            .await
            .map_err(map_db_err)?;
        Ok(res.rows_affected)
    }
}

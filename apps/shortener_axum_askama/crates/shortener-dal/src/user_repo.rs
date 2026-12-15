use async_trait::async_trait;
use chrono::Utc;
use entity::users;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use shortener_core::{
    model::{NewUser, User, UserCredentials},
    repository::{RepoResult, UserRepository},
};

use crate::{
    error::map_db_err,
    mapping::{to_credentials, to_user},
};

pub struct SeaUserRepository {
    conn: DatabaseConnection,
}

impl SeaUserRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl UserRepository for SeaUserRepository {
    async fn create(&self, new: NewUser) -> RepoResult<User> {
        let row = users::ActiveModel {
            email: Set(new.email),
            password_hash: Set(new.password_hash),
            created_at: Set(Utc::now().into()),
            ..Default::default()
        }
        .insert(&self.conn)
        .await
        .map_err(map_db_err)?;
        Ok(to_user(row))
    }

    async fn find_credentials_by_email(&self, email: &str) -> RepoResult<Option<UserCredentials>> {
        let row = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.conn)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(to_credentials))
    }

    async fn find_by_id(&self, id: i64) -> RepoResult<Option<User>> {
        let row = users::Entity::find_by_id(id).one(&self.conn).await.map_err(map_db_err)?;
        Ok(row.map(to_user))
    }
}

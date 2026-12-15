use async_trait::async_trait;
use chrono::Utc;
use entity::links;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set,
};
use shortener_core::{
    model::{Link, LinkQuery, NewLink, Page},
    repository::{LinkRepository, RepoResult},
};

use crate::{error::map_db_err, mapping::to_link};

pub struct SeaLinkRepository {
    conn: DatabaseConnection,
}

impl SeaLinkRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl LinkRepository for SeaLinkRepository {
    async fn create(&self, new: NewLink) -> RepoResult<Link> {
        let row = links::ActiveModel {
            code: Set(new.code),
            target_url: Set(new.target_url),
            user_id: Set(new.user_id),
            click_count: Set(0),
            created_at: Set(Utc::now().into()),
            expire_at: Set(new.expires_at.map(Into::into)),
            ..Default::default()
        }
        .insert(&self.conn)
        .await
        .map_err(map_db_err)?;
        Ok(to_link(row))
    }

    async fn find_by_code(&self, code: &str) -> RepoResult<Option<Link>> {
        let row = links::Entity::find()
            .filter(links::Column::Code.eq(code))
            .one(&self.conn)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(to_link))
    }

    async fn list_by_user(&self, user_id: i64, query: &LinkQuery) -> RepoResult<Page<Link>> {
        let mut select = links::Entity::find().filter(links::Column::UserId.eq(user_id));
        if let Some(term) = &query.search {
            select = select.filter(
                Condition::any()
                    .add(links::Column::Code.contains(term))
                    .add(links::Column::TargetUrl.contains(term)),
            );
        }
        let paginator = select
            .order_by_desc(links::Column::Id)
            .paginate(&self.conn, query.per_page);
        let total = paginator.num_items().await.map_err(map_db_err)?;
        let rows = paginator
            .fetch_page(query.page.saturating_sub(1))
            .await
            .map_err(map_db_err)?;

        Ok(Page {
            items: rows.into_iter().map(to_link).collect(),
            total,
            page: query.page,
            per_page: query.per_page,
        })
    }

    async fn delete_owned(&self, user_id: i64, link_id: i64) -> RepoResult<Option<Link>> {
        let found = links::Entity::find_by_id(link_id)
            .filter(links::Column::UserId.eq(user_id))
            .one(&self.conn)
            .await
            .map_err(map_db_err)?;
        let Some(row) = found else { return Ok(None) };

        let res = links::Entity::delete_by_id(link_id)
            .filter(links::Column::UserId.eq(user_id))
            .exec(&self.conn)
            .await
            .map_err(map_db_err)?;

        Ok((res.rows_affected > 0).then(|| to_link(row)))
    }
}

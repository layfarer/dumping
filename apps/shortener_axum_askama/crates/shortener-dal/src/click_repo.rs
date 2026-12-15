use std::collections::HashMap;

use async_trait::async_trait;
use entity::{clicks, links};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait, sea_query::{Expr, ExprTrait},
};
use shortener_core::{
    model::ClickEvent,
    repository::{ClickRepository, RepoResult},
};

use crate::error::map_db_err;

pub struct SeaClickRepository {
    conn: DatabaseConnection,
}

impl SeaClickRepository {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl ClickRepository for SeaClickRepository {
    async fn record_batch(&self, events: &[ClickEvent]) -> RepoResult<()> {
        if events.is_empty() {
            return Ok(());
        }
        let txn = self.conn.begin().await.map_err(map_db_err)?;

        // A link may have been deleted between the redirect and this flush.
        // Inserting its click would violate the foreign key and fail
        // the whole batch, so keep only clicks of links that still exist
        let mut ids: Vec<i64> = events.iter().map(|e| e.link_id).collect();
        ids.sort_unstable();
        ids.dedup();
        let existing: Vec<i64> = links::Entity::find()
            .select_only()
            .column(links::Column::Id)
            .filter(links::Column::Id.is_in(ids))
            .order_by_asc(links::Column::Id)
            .lock_exclusive()
            .into_tuple()
            .all(&txn)
            .await
            .map_err(map_db_err)?;

        let mut per_link: HashMap<i64, i64> = HashMap::new();
        let mut rows = Vec::with_capacity(events.len());
        for e in events.iter().filter(|e| existing.contains(&e.link_id)) {
            *per_link.entry(e.link_id).or_default() += 1;
            rows.push(clicks::ActiveModel {
                link_id: Set(e.link_id),
                clicked_at: Set(e.at.into()),
                referer: Set(e.referer.clone()),
                user_agent: Set(e.user_agent.clone()),
                ..Default::default()
            });
        }

        if !rows.is_empty() {
            clicks::Entity::insert_many(rows)
                .exec_without_returning(&txn)
                .await
                .map_err(map_db_err)?;
            for (link_id, n) in per_link {
                links::Entity::update_many()
                    .col_expr(
                        links::Column::ClickCount,
                        Expr::col(links::Column::ClickCount).add(n),
                    )
                    .filter(links::Column::Id.eq(link_id))
                    .exec(&txn)
                    .await
                    .map_err(map_db_err)?;
            }
        }

        txn.commit().await.map_err(map_db_err)
    }
}

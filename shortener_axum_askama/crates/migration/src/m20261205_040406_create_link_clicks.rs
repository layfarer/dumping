use sea_orm_migration::{prelude::*, schema::*};

use crate::m20261205_033410_create_links::Links;

#[derive(DeriveIden)]
pub enum LinkClicks {
    Table,
    Id,
    LinkId,
    ClickedAt,
    Referer,
    UserAgent,
}

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261205_040406_create_link_clicks"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(LinkClicks::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(LinkClicks::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(LinkClicks::LinkId).big_integer().not_null())
                    .col(
                        ColumnDef::new(LinkClicks::ClickedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(LinkClicks::Referer).text().null())
                    .col(ColumnDef::new(LinkClicks::UserAgent).text().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_clicks_link")
                            .from(LinkClicks::Table, LinkClicks::LinkId)
                            .to(Links::Table, Links::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_clicks_link_time")
                    .table(LinkClicks::Table)
                    .col(LinkClicks::LinkId)
                    .col(LinkClicks::ClickedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(LinkClicks::Table).to_owned())
            .await
    }
}

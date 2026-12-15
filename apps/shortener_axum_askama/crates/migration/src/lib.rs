pub use sea_orm_migration::prelude::*;

mod m20261205_032411_create_users;
mod m20261205_033410_create_links;
mod m20261205_035444_create_sessions;
mod m20261205_040406_create_link_clicks;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261205_032411_create_users::Migration),
            Box::new(m20261205_033410_create_links::Migration),
            Box::new(m20261205_035444_create_sessions::Migration),
            Box::new(m20261205_040406_create_link_clicks::Migration),
        ]
    }
}

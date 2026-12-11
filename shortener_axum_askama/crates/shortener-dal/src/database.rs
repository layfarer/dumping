use std::{str::FromStr, sync::Arc, time::Duration};

use async_trait::async_trait;
use migration::{MigrationTrait, Migrator};
use sea_orm::sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use shortener_core::repository::{
    ClickRepository, HealthProbe, LinkRepository, RepoResult, SessionRepository, UserRepository,
};

use crate::{
    DalError, SeaClickRepository, SeaLinkRepository, SeaSessionRepository, SeaUserRepository,
    error::map_db_err,
};

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String
}

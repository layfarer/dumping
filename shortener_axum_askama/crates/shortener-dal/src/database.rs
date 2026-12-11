use std::{str::FromStr, sync::Arc, time::Duration};

use async_trait::async_trait;
use migration::{Migrator, MigratorTrait};
use sea_orm::{
    DatabaseConnection, SqlxSqliteConnector,
    sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};
use shortener_core::repository::{
    ClickRepository, HealthProbe, LinkRepository, RepoResult, SessionRepository, UserRepository,
};

use crate::{
    DalError, SeaClickRepository, SeaLinkRepository, SeaSessionRepository, SeaUserRepository,
    error::map_db_err,
};

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    /// e.g. `sqlite://data/shortener.db`
    pub url: String,
    pub max_connections: u32,
}

/// All repositories, as trait objects ready to be injected into services.
#[derive(Clone)]
pub struct Repositories {
    pub users: Arc<dyn UserRepository>,
    pub links: Arc<dyn LinkRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub clicks: Arc<dyn ClickRepository>,
    pub health: Arc<dyn HealthProbe>,
}

/// Owns the SQLite connection pool.
#[derive(Clone)]
pub struct Database {
    conn: DatabaseConnection,
}

impl Database {
    /// Opens the pool with production-minded SQLite pragmas:
    ///
    /// * `WAL` journal - readers never block the (single) writer.
    /// * `foreign_key = ON` - SQLite ships with it OFF.
    /// * `busy_timeout` - wait for the write lock instead of failing at once.
    pub async fn connect(config: &DatabaseConfig) -> Result<Self, DalError> {
        let options = SqliteConnectOptions::from_str(&config.url)
            .map_err(DalError::Url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(config.max_connections)
            .connect_with(options)
            .await
            .map_err(DalError::Connect)?;

        Ok(Self {
            conn: SqlxSqliteConnector::from_sqlx_sqlite_pool(pool),
        })
    }

    /// Apply all pending migration.
    pub async fn migrate(&self) -> Result<(), DalError> {
        Migrator::up(&self.conn, None)
            .await
            .map_err(DalError::Migration)
    }

    pub async fn repositories(&self) -> Repositories {
        Repositories {
            users: Arc::new(SeaUserRepository::new(self.conn.clone())),
            links: Arc::new(SeaLinkRepository::new(self.conn.clone())),
            sessions: Arc::new(SeaSessionRepository::new(self.conn.clone())),
            clicks: Arc::new(SeaClickRepository::new(self.conn.clone())),
            health: Arc::new(self.clone()),
        }
    }

    /// Escape hatch for tests and maintenance tooling.
    pub fn connection(&self) -> &DatabaseConnection {
        &self.conn
    }

    pub async fn close(self) {
        let _ = self.conn.close().await;
    }
}

#[async_trait]
impl HealthProbe for Database {
    async fn ping(&self) -> RepoResult<()> {
        self.conn.ping().await.map_err(map_db_err)
    }
}

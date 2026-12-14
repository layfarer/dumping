//! `NoteStore` trait with 2 impl:
//!     - EmbeddedStore: same process SQLite (function call)
//!     - RemoteStore: IPC via HTTP (networt call)

use std::{sync::Mutex, time::Duration};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub trait NoteStore {
    fn add(&self, text: &str) -> Res<i64>;
    fn get(&self, id: i64) -> Res<Option<String>>;
    fn count(&self) -> Res<i64>;
}

// ----- 1. Embedded: SQLite as a library in the binary -----
pub struct EmbeddedStore {
    conn: Mutex<Connection>,
}

impl EmbeddedStore {
    pub fn open(path: &str) -> Res<Self> {
        let conn = Connection::open(path)?;
        let _ = conn.busy_timeout(Duration::from_secs(5));
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, text TEXT NOT NULL);",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}

impl NoteStore for EmbeddedStore {
    fn add(&self, text: &str) -> Res<i64> {
        let c = self.conn.lock().unwrap();
        c.execute("INSERT INTO notes(text) VALUES (?1)", params![text])?;
        Ok(c.last_insert_rowid())
    }

    fn get(&self, id: i64) -> Res<Option<String>> {
        let c = self.conn.lock().unwrap();
        Ok(
            c.query_row("SELECT text FROM notes WHERE id = ?1", params![id], |r| {
                r.get(0)
            })
            .optional()?,
        )
    }

    fn count(&self) -> Res<i64> {
        let c = self.conn.lock().unwrap();
        Ok(c.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?)
    }
}

// ------ 2. Remote: SQLite in a different process (server.rs) -----
pub struct RemoteStore {
    base: String,
    agent: ureq::Agent,
}

impl RemoteStore {
    pub fn new(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').into(),
            agent: ureq::Agent::new(),
        }
    }
}

impl NoteStore for RemoteStore {
    fn add(&self, text: &str) -> Res<i64> {
        let v: Value = self
            .agent
            .post(&format!("{}/notes", self.base))
            .send_json(json!({ "text": text }))?
            .into_json()?;

        Ok(v["id"].as_i64().ok_or("bad response")?)
    }

    fn get(&self, id: i64) -> Res<Option<String>> {
        match self.agent.get(&format!("{}/notes/{id}", self.base)).call() {
            Ok(r) => {
                let v: Value = r.into_json()?;
                Ok(v["text"].as_str().map(String::from))
            }
            Err(ureq::Error::Status(404, _)) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn count(&self) -> Res<i64> {
        let v: Value = self
            .agent
            .get(&format!("{}/count", self.base))
            .call()?
            .into_json()?;
        Ok(v["count"].as_i64().ok_or("bad response")?)
    }
}

// ------ 3. embedded TURSO -----
pub fn err<E: std::fmt::Display>(e: E) -> Box<dyn std::error::Error + Send + Sync> {
    e.to_string().into()
}

pub struct TursoStore {
    // field order = drop order: runtime must be dropped last
    conn: turso::Connection,
    _db: turso::Database,
    rt: tokio::runtime::Runtime,
}

impl TursoStore {
    pub fn open(path: &str) -> Res<Self> {
        let rt = tokio::runtime::Runtime::new()?;
        let (db, conn) = rt
            .block_on(async {
                let db = turso::Builder::new_local(path).build().await?;
                let conn = db.connect()?;
                conn.execute(
                    "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, text TEXT NOT NULL)",
                    (),
                )
                .await?;
                Ok::<_, turso::Error>((db, conn))
            })
            .map_err(err)?;
        Ok(Self { conn, _db: db, rt })
    }
}

impl NoteStore for TursoStore {
    fn add(&self, text: &str) -> Res<i64> {
        self.rt
            .block_on(async {
                self.conn
                    .execute("INSERT INTO notes(text) VALUES (?1)", [text])
                    .await?;
                let mut rows = self.conn.query("SELECT last_insert_rowid()", ()).await?;
                let id = match rows.next().await? {
                    Some(r) => r.get_value(0)?.as_integer().copied().unwrap_or(0),
                    None => 0,
                };
                Ok::<_, turso::Error>(id)
            })
            .map_err(err)
    }

    fn get(&self, id: i64) -> Res<Option<String>> {
        self.rt
            .block_on(async {
                let mut rows = self
                    .conn
                    .query("SELECT text FROM notes WHERE id = ?1", [id])
                    .await?;
                let text = match rows.next().await? {
                    Some(r) => r.get_value(0)?.as_text().cloned(),
                    None => None,
                };
                Ok::<_, turso::Error>(text)
            })
            .map_err(err)
    }

    fn count(&self) -> Res<i64> {
        self.rt
            .block_on(async {
                let mut rows = self.conn.query("SELECT COUNT(*) FROM notes", ()).await?;
                let n = match rows.next().await? {
                    Some(r) => r.get_value(0)?.as_integer().copied().unwrap_or(0),
                    None => 0,
                };
                Ok::<_, turso::Error>(n)
            })
            .map_err(err)
    }
}

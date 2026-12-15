use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

use crate::store::{EmbeddedStore, NoteStore, Res, err};

const THREADS: usize = 8;
const PER_THREAD: usize = 2000;

pub fn run() -> Res<()> {
    println!("{THREADS} concurrent writers x {PER_THREAD} inserts each\n");
    sqlite()?;
    turso()?;
    Ok(())
}

fn clean(prefix: &str) {
    if let Ok(rd) = std::fs::read_dir(".") {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(prefix) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

fn report(label: &str, d: Duration, rows: i64, extra: &str) {
    let total = THREADS * PER_THREAD;
    println!(
        "{label:<28} {d:>10.2?}  {:>8.0} inserts/s  rows={rows}{extra}",
        total as f64 / d.as_secs_f64()
    );
}

fn sqlite() -> Res<()> {
    const DB: &str = "concurrent_sqlite.db";
    clean(DB);

    let stores: Vec<EmbeddedStore> = (0..THREADS)
        .map(|_| EmbeddedStore::open(DB))
        .collect::<Res<_>>()?;

    let t = Instant::now();

    let handles: Vec<_> = stores
        .into_iter()
        .enumerate()
        .map(|(w, s)| {
            thread::spawn(move || -> Res<()> {
                for i in 0..PER_THREAD {
                    s.add(&format!("w{w}-{i}"))?;
                }
                Ok(())
            })
        })
        .collect();
    for h in handles {
        h.join().map_err(|_| "thread panicked")??;
    }

    let d = t.elapsed();
    report(
        "sqlite (single writer lock)",
        d,
        EmbeddedStore::open(DB)?.count()?,
        "",
    );
    Ok(())
}

fn turso() -> Res<()> {
    const DB: &str = "concurrent_turso.db";
    clean(DB);

    let rt = tokio::runtime::Runtime::new()?;
    let db = Arc::new(
        rt.block_on(async {
            let db = turso::Builder::new_local(DB).build().await?;
            let c = db.connect()?;
            c.pragma_update("journal_mode", "'mvcc'").await?;
            c.execute(
                "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, text TEXT NOT NULL)",
                (),
            )
            .await?;
            Ok::<_, turso::Error>(db)
        })
        .map_err(err)?,
    );

    let retries = Arc::new(AtomicU64::new(0));
    let t = Instant::now();
    let handles: Vec<_> = (0..THREADS)
        .map(|w| {
            let db = db.clone();
            let retries = retries.clone();
            thread::spawn(move || -> Res<()> {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?;
                rt.block_on(async {
                    let conn = db.connect()?;
                    conn.pragma_update("journal_mode", "'mvcc'").await?;
                    for i in 0..PER_THREAD {
                        let r = insert_concurrent(&conn, &format!("w{w}-{i}")).await?;
                        retries.fetch_add(r, Ordering::Relaxed);
                    }
                    Ok::<_, turso::Error>(())
                })
                .map_err(err)
            })
        })
        .collect();
    for h in handles {
        h.join().map_err(|_| "thread panicked")??;
    }

    let d = t.elapsed();
    let rows = rt
        .block_on(async {
            let conn = db.connect()?;
            let mut rows = conn.query("SELECT COUNT(*) FROM notes", ()).await?;
            let n = match rows.next().await? {
                Some(r) => r.get_value(0)?.as_integer().copied().unwrap_or(0),
                None => 0,
            };
            Ok::<_, turso::Error>(n)
        })
        .map_err(err)?;
    let extra = format!("  (conflict retries: {})", retries.load(Ordering::Relaxed));
    report("turso (MVCC, concurrent)", d, rows, &extra);
    Ok(())
}

async fn insert_concurrent(conn: &turso::Connection, text: &str) -> Result<u64, turso::Error> {
    let mut retries = 0;
    loop {
        conn.execute("BEGIN CONCURRENT", ()).await?;
        let res = match conn
            .execute("INSERT INTO notes(text) VALUES (?1)", [text])
            .await
        {
            Ok(_) => conn.execute("COMMIT", ()).await.map(|_| ()),
            Err(e) => Err(e),
        };
        match res {
            Ok(()) => return Ok(retries),
            Err(e) => {
                let _ = conn.execute("ROLLBACK", ()).await;
                let msg = e.to_string().to_lowercase();
                if msg.contains("conflict") || msg.contains("busy") {
                    retries += 1;
                } else {
                    return Err(e);
                }
            }
        }
    }
}

mod bench;
mod server;
mod store;

use std::env;
use std::time::Instant;
use store::{EmbeddedStore, NoteStore, RemoteStore, Res, TursoStore};

fn main() -> Res<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("embedded") => demo(
            "sqlite embedded (in-process)",
            &EmbeddedStore::open("embedded.db")?,
        ),
        Some("server") => {
            let addr = env::var("BIND").unwrap_or("127.0.0.1:4000".into());
            tokio::runtime::Runtime::new()?.block_on(server::run(&addr, "server.db"));
            Ok(())
        }
        Some("client") => {
            let url = env::var("SERVER_URL").unwrap_or("http://127.0.0.1:4000".into());
            demo("client -> server (http)", &RemoteStore::new(&url))
        }
        Some("turso") => demo(
            "turso embedded (Rust engine)",
            &TursoStore::open("turso.db")?,
        ),
        Some("concurrent") => bench::run(),
        _ => {
            eprintln!(
                "usage: cargo run --release -- <embedded | server | client | turso | concurrent>"
            );
            Ok(())
        }
    }
}

fn demo(label: &str, s: &dyn NoteStore) -> Res<()> {
    const N: usize = 2000;

    let t = Instant::now();
    let mut last = 0;
    for i in 0..N {
        last = s.add(&format!("note #{i}"))?;
    }
    let w = t.elapsed();

    let t = Instant::now();
    for i in 0..N {
        s.get(last - (i as i64 % 100))?;
    }
    let r = t.elapsed();

    println!("=== {label} ===");
    println!(
        "{N} writes: {w:?}  ({:.1} µs/op)",
        w.as_micros() as f64 / N as f64
    );
    println!(
        "{N} reads : {r:?}  ({:.1} µs/op)",
        r.as_micros() as f64 / N as f64
    );
    println!("rows in db: {}", s.count()?);
    Ok(())
}

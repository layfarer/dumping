//! Chạy: `cargo run --example kv_store`.

use tree_theory::lsm::{LsmTree, Options, Result};

fn main() -> Result<()> {
    let dir = std::env::temp_dir().join("tree_theory_kv");
    let mut db = LsmTree::open(&dir, Options::default())?;
    db.put(b"a", b"1")?;
    db.put(b"b", b"2")?;
    db.flush()?;
    db.delete(b"b")?;
    println!("a = {:?}", db.get(b"a")?);
    println!("b = {:?}", db.get(b"b")?);
    println!("data nằm tại {}", dir.display());
    Ok(())
}

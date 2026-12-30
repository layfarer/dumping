use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use proptest::prelude::*;
use tree_theory::lsm::{LsmTree, Options};

/// Thư mục tạm, tự xóa khi drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("tree_theory_{}_{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn small() -> Options {
    Options {
        memtable_limit: 64,
        compaction_threshold: 3,
        sync_writes: false,
    }
}

#[test]
fn recovers_and_discards_torn_tail() {
    let dir = TempDir::new();
    let options = Options::default();
    LsmTree::open(&dir.0, options.clone())
        .unwrap()
        .put(b"a", b"1")
        .unwrap();
    fs::OpenOptions::new()
        .append(true)
        .open(dir.0.join("wal.log"))
        .unwrap()
        .write_all(b"rac")
        .unwrap();

    let mut db = LsmTree::open(&dir.0, options.clone()).unwrap();
    assert_eq!(db.get(b"a").unwrap(), Some(b"1".to_vec()));
    db.put(b"b", b"2").unwrap();
    drop(db);

    let db = LsmTree::open(&dir.0, options).unwrap();
    assert_eq!(db.get(b"b").unwrap(), Some(b"2".to_vec()));
}

#[test]
fn reports_corruption_in_the_middle() {
    let dir = TempDir::new();
    let mut db = LsmTree::open(&dir.0, Options::default()).unwrap();
    db.put(b"a", b"1").unwrap();
    db.put(b"b", b"2").unwrap();
    drop(db);

    let path = dir.0.join("wal.log");
    let mut bytes = fs::read(&path).unwrap();
    bytes[13] ^= 0xff; // Làm hỏng key của record đầu.
    fs::write(&path, bytes).unwrap();
    assert!(LsmTree::open(&dir.0, Options::default()).is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn matches_std(ops in prop::collection::vec((0u8..10, any::<u8>(), any::<u16>()), 0..300)) {
        let dir = TempDir::new();
        let mut db = LsmTree::open(&dir.0, small()).unwrap();
        let mut model = BTreeMap::new();
        for (op, k, v) in ops {
            let (key, value) = (vec![k], v.to_le_bytes().to_vec());
            match op {
                0..=5 => {
                    db.put(&key, &value).unwrap();
                    model.insert(key.clone(), value);
                }
                6..=7 => {
                    db.delete(&key).unwrap();
                    model.remove(&key);
                }
                8 => db.flush().unwrap(),
                _ => {
                    drop(db);
                    db = LsmTree::open(&dir.0, small()).unwrap();
                }
            }
            prop_assert_eq!(db.get(&key).unwrap(), model.get(&key).cloned());
        }
        db.flush().unwrap();
        db.compact().unwrap();
        for k in 0..=u8::MAX {
            prop_assert_eq!(db.get(&[k]).unwrap(), model.get(&vec![k]).cloned());
        }
    }
}

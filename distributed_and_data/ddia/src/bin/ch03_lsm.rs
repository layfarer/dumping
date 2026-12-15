//! Ch3 - Storage engines: a mini LSM-tree (the idea behind LevelDB, RocksDB, Cassandra).
//!
//! Writes are cheap: they go to a sorted in-memory table (memtable) which is
//! flushed as an immutable sorted segment (SSTable). Nothing is updated in place.
//! The price is paid on reads (check several places) and in compaction.

use std::collections::BTreeMap;

const MEMTABLE_LIMIT: usize = 3;

/// `None` is a tombstone: a marker meaning "this key was deleted"
type Value = Option<String>;

#[derive(Default)]
struct Lsm {
    memtable: BTreeMap<String, Value>,
    /// Immutable sorted segments, oldest first.
    segments: Vec<Vec<(String, Value)>>,
}

impl Lsm {
    fn put(&mut self, key: &str, value: &str) {
        self.write(key, Some(value.to_string()));
    }

    fn delete(&mut self, key: &str) {
        // A delete is just another write. The old value still exists in older segments.
        self.write(key, None);
    }

    fn write(&mut self, key: &str, value: Value) {
        self.memtable.insert(key.to_string(), value);
        if self.memtable.len() >= MEMTABLE_LIMIT {
            self.flush();
        }
    }

    /// Memtable (sorted, in memory) -> new immutable sorted segment.
    fn flush(&mut self) {
        let segment: Vec<_> = std::mem::take(&mut self.memtable).into_iter().collect();
        println!(
            "  [flush]     segment #{} written ({} entries)",
            self.segments.len(),
            segment.len()
        );
        self.segments.push(segment);
    }

    /// Read path: memtable first, then segments from newest to oldest.
    /// Returns the value and how many places had to be checked (read amplification).
    fn get(&self, key: &str) -> (Option<&str>, usize) {
        let mut probes = 1;
        if let Some(value) = self.memtable.get(key) {
            return (value.as_deref(), probes);
        }
        for segment in self.segments.iter().rev() {
            probes += 1;
            // Segments are sorted, so binary search works.
            if let Ok(i) = segment.binary_search_by(|(k, _)| k.as_str().cmp(key)) {
                return (segment[i].1.as_deref(), probes);
            }
        }
        (None, probes)
    }

    /// Merge all segments into one: newest value wins, tombstones are dropped.
    fn compact(&mut self) {
        let before: usize = self.segments.iter().map(Vec::len).sum();
        let mut merged: BTreeMap<String, Value> = BTreeMap::new();
        // Oldest first, so newer entries overwrite older ones.
        for segment in self.segments.drain(..) {
            merged.extend(segment);
        }
        // Dropping tombstones is only safe because we merged ALL segments.
        let compacted: Vec<_> = merged.into_iter().filter(|(_, v)| v.is_some()).collect();
        println!(
            "  [compact] {before} entries -> {} entries in 1 segment",
            compacted.len()
        );
        self.segments.push(compacted);
    }
}

fn show(db: &Lsm, key: &str) {
    let (value, probes) = db.get(key);
    println!("  get({key}) = {value:?}  (checked {probes} places)");
}

fn main() {
    let mut db = Lsm::default();

    println!("== writes: append / overwrite / delete, never update in place ==");
    db.put("a", "1");
    db.put("b", "2");
    db.put("c", "3");
    db.put("a", "10"); // newer version of "a" lives in a newer segment
    db.put("d", "4");
    db.put("b", "20");
    db.delete("c"); // tombstone
    db.put("e", "5");
    db.put("f", "6");

    println!("\n== reads: the further back the data, the more places to check ==");
    show(&db, "f"); // newest data
    show(&db, "a"); // overwritten key: newest version wins
    show(&db, "c"); // deleted: tombstone hides the old value
    show(&db, "zzz"); // missing key must check EVERYTHING (real systems add Bloom filters)

    println!("\n== compaction: pay once in the background, reads get cheaper ==");
    db.compact();
    show(&db, "a");
    show(&db, "c");
    show(&db, "zzz");
}

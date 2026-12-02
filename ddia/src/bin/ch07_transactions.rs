//! Ch7 - Transactions: two classic anomalies and how to prevent them.
//!
//! 1. Lost update: two read-modify-write cycles overwrite each other.
//!    Fix: compare-and-set (optimistic concurrency control) + retry.
//! 2. Write skew: two transactions read the same data, then write DIFFERENT rows,
//!    together breaking an invariant. Snapshot isolation does NOT catch this.
//!    Fix: serializable isolation (here: abort if what you read has changed).

use std::collections::BTreeMap;

// ----- 1. Lost Update -----

struct Versioned {
    value: i64,
    version: u64,
}

impl Versioned {
    fn set(&mut self, value: i64) {
        self.value = value;
        self.version += 1;
    }

    /// Succeeds only if nobody wrote since we read 'expected_version'.
    fn compare_and_set(&mut self, expected_version: u64, value: i64) -> bool {
        if self.version == expected_version {
            self.set(value);
            true
        } else {
            false
        }
    }
}

fn lost_update() {
    println!("== 1. Lost updates: two clients each add 1 to a counter (expected: 2) ==\n");

    // Naive: both read first, the both write back "what I read + 1"
    let mut counter = Versioned {
        value: 0,
        version: 0,
    };
    let (a_read, b_read) = (counter.value, counter.value);
    counter.set(a_read + 1);
    counter.set(b_read + 1);
    println!(
        "  naive read-modify-write : {}     <- one increment lost",
        counter.value
    );

    // optimistic: B's write is rejected because the version changed, so B retries
    let mut counter = Versioned {
        value: 0,
        version: 0,
    };
    let (a_val, a_ver) = (counter.value, counter.version);
    let (b_val, b_ver) = (counter.value, counter.version);
    assert!(counter.compare_and_set(a_ver, a_val + 1));
    if !counter.compare_and_set(b_ver, b_val + 1) {
        println!("  compare-and-set         :       <- B rejected, B retries with fresh read");
        let (val, ver) = (counter.value, counter.version);
        assert!(counter.compare_and_set(ver, val + 1));
    }
    println!("  after retry             : {}", counter.value);
}

// ----- 2. Write skew -----

type Roster = BTreeMap<&'static str, bool>; // doctor -> on call?

fn on_call(roster: &Roster) -> usize {
    roster.values().filter(|&&on| on).count()
}

/// Rule: a doctor may go off call only if at least 2 are on call.
/// The decision is made from a SNAPSHOT taken when the transaction began.
struct Tx {
    snapshot: Roster,
    who: &'static str,
    allowed: bool,
}

fn begin(db: &Roster, who: &'static str) -> Tx {
    let snapshot = db.clone();
    let allowed = on_call(&snapshot) >= 2;
    Tx {
        snapshot,
        who,
        allowed,
    }
}

/// Snapshot isolation only detects two writers touching the SAME row.
/// Alice and Bob write different rows, so both commits go through.
fn commit_snapshot_isolation(db: &mut Roster, tx: &Tx) -> bool {
    if tx.allowed {
        db.insert(tx.who, false);
    }
    tx.allowed
}

/// Serializable (simplified):: abort if anything this transaction READ has changed since.
fn commit_serializable(db: &mut Roster, tx: &Tx) -> bool {
    if !tx.allowed || tx.snapshot != *db {
        return false;
    }
    db.insert(tx.who, false);
    true
}

fn write_skew() {
    println!("\n== 2. write skew: 'at least one doctor must stay on call' ==\n");
    let initial: Roster = BTreeMap::from([("alice", true), ("bob", true)]);

    let mut db = initial.clone();
    let (t1, t2) = (begin(&db, "alice"), begin(&db, "bob"));
    commit_snapshot_isolation(&mut db, &t1);
    commit_snapshot_isolation(&mut db, &t2);
    println!(
        "   snapshot isolation : {} on call     <- invariant broken",
        on_call(&db)
    );

    let mut db = initial.clone();
    let (t1, t2) = (begin(&db, "alice"), begin(&db, "bob"));
    let c1 = commit_serializable(&mut db, &t1);
    let c2 = commit_serializable(&mut db, &t2);
    println!(
        "   serializable       : {} on call    (alice committed={c1}, bob committed={c2})",
        on_call(&db)
    );
}

fn main() {
    lost_update();
    write_skew();
}

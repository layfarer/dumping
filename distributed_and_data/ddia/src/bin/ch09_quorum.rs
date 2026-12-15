//! Ch5/Ch9 - Quorums: with n replicas, a write ACKed by w and a read from r always
//! overlap in at least one replica if w + r > n, so the read sees the latest write.
//!
//! We prove it by brute force: enumerate EVERY set of replicas that could receive the
//! write and EVERY set that could serve the read.

/// All subsets of `n` replicas with exactly `k` members, as bitmasks.
fn masks(n: u32, k: u32) -> impl Iterator<Item = u32> {
    (0u32..(1 << n)).filter(move |m| m.count_ones() == k)
}

/// Returns (stale reads, total combinations).
/// Replica version 1 = has the latest write, version 0 = still has the old value.
fn stale_reads(n: u32, w: u32, r: u32) -> (usize, usize) {
    let (mut stale, mut total) = (0, 0);
    for write_set in masks(n, w) {
        let versions: Vec<u64> = (0..n).map(|i| u64::from((write_set >> i) & 1)).collect();
        for read_set in masks(n, r) {
            // The reader asks the replicas in `read_set` and keeps the highest version.
            let newest = (0..n)
                .filter(|&i| (read_set >> i) & 1 == 1)
                .map(|i| versions[i as usize])
                .max()
                .expect("read set is never empty");
            total += 1;
            if newest == 0 {
                stale += 1;
            }
        }
    }

    (stale, total)
}

fn main() {
    println!(
        "{:>3} {:>3} {:>3}  {:>9}  stale reads",
        "n", "w", "r", "w + r > n",
    );
    for (n, w, r) in [
        (3, 2, 2),
        (3, 1, 1),
        (3, 3, 1),
        (3, 1, 3),
        (5, 3, 3),
        (5, 2, 2),
    ] {
        let (stale, total) = stale_reads(n, w, r);
        println!(
            "{n:>3} {w:>3} {r:>3}  {:>9}  {stale} of {total} combinations",
            w + r > n
        );
    }
    println!();
    println!("w + r > n  => 0 stale reads (quorum overlap).");
    println!(
        "Trade-off: bigger w or r means more replicas must be up, so lower availability / higher latency."
    );
    println!(
        "Note: this ignores concurrent writes and sloppy quorums, which weaken the guarantee in practice."
    );
}

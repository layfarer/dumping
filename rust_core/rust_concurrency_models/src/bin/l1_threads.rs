//! Lesson 1: OS threads and data parallelism (fork-join).

use std::thread;

fn main() {
    let data: Vec<u64> = (1..=1_000_000).collect();
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = data.len().div_ceil(workers);

    // Scoped threads may borrow `data`, because they are joined before the scope ends
    let total: u64 = thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });

    println!("{workers} workers, total = {total}");
}

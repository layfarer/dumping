use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

const THREADS: usize = 4;
const ITERS: u64 = 1_000_000;

fn main() {
    // Mutex plays the role of a binary semaphore: lock() is P, drop of the guard is V.
    let locked = Mutex::new(0u64);
    // Atomic is a single hardware instruction (lock xadd), far cheaper than a mutex.
    let atomic = AtomicU64::new(0);

    // Scoped threads can borrow locals and are joined automatically at the end of scope.
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..ITERS {
                    *locked.lock().unwrap() += 1;
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });

    let expected = THREADS as u64 * ITERS;
    println!("mutex  = {} (expected {expected})", locked.lock().unwrap());
    println!(
        "atomic = {} (expected {expected})",
        atomic.load(Ordering::Relaxed)
    );
}

//! Lesson 3: atomics and memory ordering.

use std::{
    hint,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread,
};

fn main() {
    // 1. A counter: only atomicity matters, so `Relaxed` is enough
    let counter = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("counter = {}", counter.load(Ordering::Relaxed));

    // 2. Publishing data: `Release` pairs with `Acquire`
    let data = AtomicU64::new(0);
    let ready = AtomicBool::new(false);
    thread::scope(|s| {
        s.spawn(|| {
            data.store(42, Ordering::Relaxed);
            ready.store(true, Ordering::Release);
        });
        s.spawn(|| {
            while !ready.load(Ordering::Acquire) {
                hint::spin_loop();
            }
            println!("data = {}", data.load(Ordering::Relaxed));
        });
    });

    // 3. Compare-and-swap: update only if nobody changed the value meanwhile
    let max = AtomicU64::new(0);
    thread::scope(|s| {
        for value in [3, 9, 4, 7] {
            let max = &max;
            s.spawn(move || {
                let mut seen = max.load(Ordering::Relaxed);
                while value > seen {
                    match max.compare_exchange_weak(
                        seen,
                        value,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => break,
                        Err(current) => seen = current,
                    }
                }
            });
        }
    });
    println!("max = {}", max.load(Ordering::Relaxed));
}

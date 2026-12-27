//! Allocation: growing, pre-sizing and reusing buffers.

use std::{fmt::Write, hint::black_box};

use performance::bench;

const N: usize = 1_000_000;

fn main() {
    bench("Vec::new + push", || {
        let mut v = Vec::new();
        (0..N).for_each(|i| v.push(black_box(i)));
        v
    });
    bench("Vec::with_capacity + push", || {
        let mut v = Vec::with_capacity(N);
        (0..N).for_each(|i| v.push(black_box(i)));
        v
    });
    bench("format! per item", || {
        (0..N).map(|i| format!("item-{i}").len()).sum::<usize>()
    });
    let mut buffer = String::new();
    bench("reused String + write!", || {
        (0..N)
            .map(|i| {
                buffer.clear(); // keeps the capacity
                write!(buffer, "item-{i}").unwrap();
                buffer.len()
            })
            .sum::<usize>()
    });
}

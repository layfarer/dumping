//! A tiny benchmark helper and the kernels being compared.

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

/// Runs `f` once to warm up, then reports the median of 9 timed runs.
pub fn bench<T>(name: &str, mut f: impl FnMut() -> T) -> Duration {
    black_box(f());
    let mut samples: Vec<Duration> = (0..9)
        .map(|_| {
            let start = Instant::now();
            black_box(f()); // stops the optimizer from removing the work
            start.elapsed()
        })
        .collect();
    samples.sort();
    let median = samples[samples.len() / 2];
    println!("{name:<28} {median:>12.3?}");
    median
}

pub fn sum_rows(data: &[u64], n: usize) -> u64 {
    let mut total = 0;
    for row in 0..n {
        for col in 0..n {
            total += data[row * n + col];
        }
    }
    total
}

pub fn sum_cols(data: &[u64], n: usize) -> u64 {
    let mut total = 0;
    for col in 0..n {
        for row in 0..n {
            total += data[row * n + col];
        }
    }
    total
}

/// One dependency chain: float addition is not reordered by the compiler.
pub fn sum_serial_f32(data: &[f32]) -> f32 {
    data.iter().sum()
}

/// Eight independent lanes, which the compiler can auto-vectorize.
pub fn sum_lanes_f32(data: &[f32]) -> f32 {
    let (chunks, rest) = data.as_chunks::<8>();
    let mut lanes = [0.0f32; 8];
    for chunk in chunks {
        for (lane, x) in lanes.iter_mut().zip(chunk) {
            *lane += x;
        }
    }
    lanes.iter().sum::<f32>() + rest.iter().sum::<f32>()
}

pub fn sum_serial_i32(data: &[i32]) -> i32 {
    data.iter().sum()
}

/// Eight independent lanes, which the compiler can auto-vectorize.
pub fn sum_lanes_i32(data: &[i32]) -> i32 {
    let (chunks, rest) = data.as_chunks::<8>();
    let mut lanes = [0i32; 8];
    for chunk in chunks {
        for (lane, x) in lanes.iter_mut().zip(chunk) {
            *lane += x;
        }
    }
    lanes.iter().sum::<i32>() + rest.iter().sum::<i32>()
}


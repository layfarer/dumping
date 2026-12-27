//! Breaking a dependency chain so the CPU can work in parallel (SIMD).

use std::hint::black_box;

use performance::{bench, sum_lanes_f32, sum_lanes_i32, sum_serial_f32, sum_serial_i32};

fn main() {
    let data: Vec<f32> = (0..1_000_000_000).map(|i| (i % 4) as f32).collect();
    bench("serial f32 sum", || sum_serial_f32(black_box(&data)));
    bench("8-lane f32 sum", || sum_lanes_f32(black_box(&data)));

    println!();

    let data: Vec<i32> = (0..1_000_000_000).map(|i| i % 4).collect();
    bench("serial i32 sum", || sum_serial_i32(black_box(&data)));
    bench("8-lane i32 sum", || sum_lanes_i32(black_box(&data)));
}

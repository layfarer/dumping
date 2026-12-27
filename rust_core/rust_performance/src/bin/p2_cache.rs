//! Cache locality: access order and data layout (AoS vs SoA).

use std::hint::black_box;

use performance::{bench, sum_cols, sum_rows};

const N: usize = 8192;

#[derive(Clone, Copy)]
struct Particle {
    mass: u64,
    _other: [u64; 7], // data this loop does not need
}

fn main() {
    let matrix = vec![1u64; N * N];
    bench("row-major traversal", || sum_rows(black_box(&matrix), N));
    bench("column-major traversal", || sum_cols(black_box(&matrix), N));

    let aos = vec![
        Particle {
            mass: 1,
            _other: [0; 7]
        };
        1_000_000
    ];
    let soa_mass = vec![1u64; 1_000_000];
    bench("array of structs", || {
        black_box(&aos).iter().map(|p| p.mass).sum::<u64>()
    });
    bench("struct of arrays", || {
        black_box(&soa_mass).iter().sum::<u64>()
    });
}

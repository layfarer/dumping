use std::hint::black_box;
use std::time::Instant;
use verus_pgo::{Op, run};

/// PRNG (xorshift64)
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn generate(len: usize, add: u64, mut seed: u64) -> Vec<Op> {
    (0..len)
        .map(|_| {
            let x = next(&mut seed);
            if x % 1000 < add {
                return Op::Add(x);
            }
            match (x >> 32) % 4 {
                0 => Op::Xor(x),
                1 => Op::And(x),
                2 => Op::Or(x),
                _ => Op::Shr(x),
            }
        })
        .collect()
}

fn main() {
    let mut args = std::env::args().skip(1).filter_map(|s| s.parse().ok());
    let seed = args.next().unwrap_or(42);
    let add = args.next().unwrap_or(997);
    let ops = generate(1_000_000, add, seed);

    let start = Instant::now();
    let result = (0..500).fold(0, |acc, _| run(black_box(&ops), acc));
    println!("result = {result}, time = {:?}", start.elapsed());
}

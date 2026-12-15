//! Ch1 - Scalability: describe performance with percentiles, not averages.
//!
//! The mean looks healthy while 1 in 50 requests is painfully slow.
//! And if one user request fans out to many backend calls, the slow tail
//! hits almost everyone ("tail latency amplification").

/// Deterministic PRNG (xorshift64*)
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform float in [0, 1).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let idx = (p / 100.0 * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx]
}

fn main() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let slow_rate = 0.02;

    // Most requests take 20-40ms, but 2% hit a slow path (GC pause, cold cache, queuing, ...)
    let mut latencies: Vec<f64> = (0..10_000)
        .map(|_| {
            let base = 20.0 + rng.next_f64() * 20.0;
            if rng.next_f64() < slow_rate {
                base + 500.0 + rng.next_f64() * 1500.0
            } else {
                base
            }
        })
        .collect();
    latencies.sort_unstable_by(f64::total_cmp);

    let mean = latencies.iter().sum::<f64>() / latencies.len() as f64;
    println!("mean  : {mean:8.1} ms   <- looks fine");
    for p in [50.0, 90.0, 99.0, 99.9] {
        println!("p{p:<5}: {:8.1} ms", percentile(&latencies, p));
    }

    // One page load = several backend calls. It is only as fast as the slowest one
    println!();
    for fan_out in [1, 10, 50] {
        let p_slow = 1.0 - (1.0 - slow_rate).powi(fan_out);
        println!(
            "fan-out {fan_out:>2}: {:5.1}% of page loads hit at least one slow call",
            p_slow * 100.0
        );
    }
}

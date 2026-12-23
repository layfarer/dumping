use std::thread;
use std::time::Instant;

/// Each thread sums its own chunk locally. Only the final merge touches shared state,
/// so there is no mutex in the hot loop.
fn sum_parallel(data: &[u64], threads: usize) -> u64 {
    let chunk = data.len().div_ceil(threads);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|c| s.spawn(move || c.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// Theoretical speedup. p = parallel fraction, n = number of cores.
fn amdahl(p: f64, n: f64) -> f64 {
    1.0 / ((1.0 - p) + p / n)
}

fn main() {
    let data: Vec<u64> = (0..200_000_000).collect();
    // available_parallelism is the std way to ask for the core count.
    let cores = thread::available_parallelism().map_or(1, |n| n.get());

    let t = Instant::now();
    let seq: u64 = data.iter().sum();
    let t1 = t.elapsed();

    let t = Instant::now();
    let par = sum_parallel(&data, cores);
    let tp = t.elapsed();
    assert_eq!(seq, par);

    let speedup = t1.as_secs_f64() / tp.as_secs_f64();
    println!("cores = {cores}");
    println!("T1 = {t1:?}, Tp = {tp:?}");
    println!(
        "speedup = {speedup:.2}, efficiency = {:.2}",
        speedup / cores as f64
    );
    println!(
        "Amdahl p=0.95: {:.2}x on {cores} cores, limit {:.1}x",
        amdahl(0.95, cores as f64),
        amdahl(0.95, f64::INFINITY)
    );
}

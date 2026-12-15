//! # 04. Shard key: key lớn nhất quyết định ngày tồi tệ nhất của bạn
//!
//! Sharding chia dữ liệu theo key. Nếu 1 key (một celebrity, một tenant lớn)
//! nhận quá nhiều traffic, shard chứa nó quá tải trong khi các shard khác nhàn
//! rỗi — thêm shard cũng KHÔNG giúp vì 1 key luôn nằm trên 1 shard.
//!
//! Cách giảm: **key salting** – tách hot key thành nhiều key con
//! (`celeb#0`, `celeb#1`, ...) rải ra nhiều shard. Khi đọc phải gộp lại.

use sysdesign::{banner, fnv1a, Rng};

const SHARDS: usize = 4;

fn shard_of(key: &str) -> usize {
    (fnv1a(key) % SHARDS as u64) as usize
}

fn print_load(label: &str, load: &[u64]) {
    let total: u64 = load.iter().sum();
    println!("{label}");
    for (i, l) in load.iter().enumerate() {
        let pct = *l as f64 * 100.0 / total as f64;
        println!("  shard {i}: {:>6} req ({:>5.1}%) {}", l, pct, "#".repeat((pct / 2.0) as usize));
    }
}

fn main() {
    let mut rng = Rng::new(42);
    let requests = 100_000;

    banner("Không salting: 50% traffic đổ vào 1 key nổi tiếng");
    let mut load = vec![0u64; SHARDS];
    for _ in 0..requests {
        let key = if rng.chance(0.5) {
            "celebrity".to_string() // hot key
        } else {
            format!("user{}", rng.below(10_000)) // phần còn lại rải đều
        };
        load[shard_of(&key)] += 1;
    }
    print_load("Phân bố tải:", &load);

    banner("Có salting: celebrity được tách thành 8 key con");
    let mut load = vec![0u64; SHARDS];
    for _ in 0..requests {
        let key = if rng.chance(0.5) {
            // Thêm hậu tố ngẫu nhiên => các key con rơi vào nhiều shard.
            format!("celebrity#{}", rng.below(8))
        } else {
            format!("user{}", rng.below(10_000))
        };
        load[shard_of(&key)] += 1;
    }
    print_load("Phân bố tải:", &load);
    println!("\nĐánh đổi: ghi dễ rải đều, nhưng đọc `celebrity` phải hỏi cả 8 key con rồi gộp.");
}

//! # 07. Quorum: vì sao R + W > N giúp các replica "đồng ý"
//!
//! Có N bản sao. Ghi phải được W bản xác nhận. Đọc hỏi R bản.
//! Nếu R + W > N thì tập W node (đã ghi) và tập R node (đang đọc) LUÔN giao
//! nhau ít nhất 1 node => đọc chắc chắn gặp ít nhất 1 bản mới nhất.
//!
//! Demo chạy Monte Carlo: ghi vào W node ngẫu nhiên, đọc từ R node ngẫu nhiên,
//! đếm số lần đọc phải bản cũ.

use sysdesign::{banner, Rng};

/// Chọn ngẫu nhiên `k` chỉ số khác nhau trong 0..n (Fisher-Yates một phần).
fn pick(rng: &mut Rng, n: usize, k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..n).collect();
    for i in 0..k {
        let j = i + rng.below((n - i) as u64) as usize;
        idx.swap(i, j);
    }
    idx.truncate(k);
    idx
}

fn trial(rng: &mut Rng, n: usize, w: usize, r: usize) -> bool {
    // version[i] = phiên bản mà node i đang giữ. Ban đầu tất cả = 1 (cũ).
    let mut version = vec![1u32; n];
    for i in pick(rng, n, w) {
        version[i] = 2; // ghi mới (v2) chỉ tới W node
    }
    // Đọc R node, lấy version lớn nhất mà ta thấy.
    let seen = pick(rng, n, r).into_iter().map(|i| version[i]).max().unwrap();
    seen == 2 // true = đọc được bản mới nhất
}

fn main() {
    banner("Quorum: N=5, thử nhiều cấu hình (R, W)");
    let n = 5;
    let mut rng = Rng::new(7);
    println!("{:<4} {:<4} {:<8} {:<14} {}", "R", "W", "R+W>N?", "đọc bản mới", "nhận xét");
    for (r, w) in [(1, 1), (2, 2), (1, 5), (3, 3), (2, 4), (5, 1)] {
        let trials = 20_000;
        let fresh = (0..trials).filter(|_| trial(&mut rng, n, w, r)).count();
        let overlap = r + w > n;
        println!(
            "{:<4} {:<4} {:<8} {:>6.2}%        {}",
            r, w, overlap,
            fresh as f64 * 100.0 / trials as f64,
            if overlap { "luôn thấy bản mới (100%)" } else { "có thể đọc bản cũ" }
        );
    }
    println!("\nR=1,W=5: ghi chậm (đợi cả 5), đọc nhanh. R=5,W=1: ngược lại.");
    println!("R=W=3 (N=5) cân bằng và chịu được 2 node chết.");
}

//! # 23. Tail latency: fan-out tới 100 server thì p99 thành vấn đề của mọi người
//!
//! Mỗi server: 99% request nhanh (~10ms), 1% chậm (~500ms) => p99 của 1 server là "chậm".
//!
//! Nhưng 1 request của user có thể fan-out tới 100 server và phải chờ TẤT CẢ.
//! Xác suất ít nhất 1 server chậm = 1 - 0.99^100 ≈ 63%.
//! Nghĩa là: với fan-out, trường hợp "hiếm" của 1 server trở thành trường hợp THƯỜNG
//! của người dùng.
//!
//! Giảm nhẹ: **hedged request** – nếu server chưa trả lời sau p95, gửi thêm 1 bản
//! sang replica khác và lấy bản về trước.

use sysdesign::{Rng, banner, percentile};

/// Latency 1 lần gọi server (ms): 99% ~ 8-12ms, 1% ~ 450-550ms.
fn server_latency(rng: &mut Rng) -> f64 {
    if rng.chance(0.01) {
        450.0 + rng.next_f64() * 100.0
    } else {
        8.0 + rng.next_f64() * 4.0
    }
}

fn summarize(label: &str, mut samples: Vec<f64>) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "{label:<28} p50={:>6.1}ms  p99={:>6.1}ms",
        percentile(&samples, 50.0),
        percentile(&samples, 99.0)
    );
}

fn main() {
    let mut rng = Rng::new(11);
    let n = 20_000;

    banner("1 server");
    summarize(
        "gọi 1 server",
        (0..n).map(|_| server_latency(&mut rng)).collect(),
    );

    banner("Fan-out 100 server, đợi tất cả (latency = max)");
    let fanout: Vec<f64> = (0..n)
        .map(|_| {
            (0..100)
                .map(|_| server_latency(&mut rng))
                .fold(0.0, f64::max)
        })
        .collect();
    let slow = fanout.iter().filter(|&&l| l > 100.0).count() as f64 * 100.0 / n as f64;
    summarize("fan-out 100", fanout);
    println!(
        "Tỉ lệ request bị chậm: {slow:.1}%   (lý thuyết: {:.1}%)",
        (1.0 - 0.99f64.powi(100)) * 100.0
    );

    banner("Fan-out 100 + hedged request (gửi lại sau 20ms)");
    let hedge_after = 20.0;
    let hedged: Vec<f64> = (0..n)
        .map(|_| {
            (0..100)
                .map(|_| {
                    let first = server_latency(&mut rng);
                    if first <= hedge_after {
                        first
                    } else {
                        // Chưa xong sau 20ms => gửi bản thứ 2, lấy bản về trước.
                        first.min(hedge_after + server_latency(&mut rng))
                    }
                })
                .fold(0.0, f64::max)
        })
        .collect();
    summarize("fan-out 100 + hedging", hedged);
    println!(
        "\nHedging chỉ tăng ~1% tải nhưng kéo p50 từ ~480ms xuống ~30ms (63% request không còn dính server chậm)."
    );
    println!(
        "p99 vẫn cao vì còn ~1% request mà CẢ 2 bản cùng chậm – muốn giảm nữa cần thêm timeout/hedge bậc 2."
    );
}

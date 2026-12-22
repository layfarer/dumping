//! # 22. Rate limiting: token bucket vs sliding window
//!
//! Giới hạn: 5 request / 10 giây.
//!
//! **Token bucket**: xô chứa tối đa `capacity` token, nạp đều `rate` token/giây.
//! Mỗi request lấy 1 token. Cho phép *burst* tới `capacity` rồi bị kéo về tốc độ
//! trung bình. Rất rẻ (chỉ lưu 2 số), phổ biến nhất.
//!
//! **Sliding window log**: lưu timestamp các request gần đây, đếm trong cửa sổ
//! 10 giây gần nhất. Chính xác từng giây, không bao giờ vượt 5/10s, nhưng tốn bộ nhớ
//! (O(số request trong cửa sổ)).
//!
//! Dùng thời gian ảo (giây) để kết quả xác định.

use std::collections::VecDeque;
use sysdesign::banner;

struct TokenBucket {
    capacity: f64,
    tokens: f64,
    rate_per_sec: f64,
    last: f64,
}
impl TokenBucket {
    fn allow(&mut self, now: f64) -> bool {
        // Nạp token theo thời gian đã trôi qua (không vượt capacity).
        self.tokens = (self.tokens + (now - self.last) * self.rate_per_sec).min(self.capacity);
        self.last = now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

struct SlidingWindow {
    limit: usize,
    window: f64,
    log: VecDeque<f64>,
}
impl SlidingWindow {
    fn allow(&mut self, now: f64) -> bool {
        // Bỏ các timestamp đã trượt ra khỏi cửa sổ.
        while let Some(&t) = self.log.front() {
            if now - t >= self.window {
                self.log.pop_front();
            } else {
                break;
            }
        }
        if self.log.len() < self.limit {
            self.log.push_back(now);
            true
        } else {
            false
        }
    }
}

fn main() {
    // Kịch bản: 8 request dồn ở t=0, rồi mỗi 1 giây 1 request tới t=20.
    let mut times: Vec<f64> = vec![0.0; 8];
    times.extend((1..=20).map(|t| t as f64));

    let mut tb = TokenBucket {
        capacity: 5.0,
        tokens: 5.0,
        rate_per_sec: 0.5,
        last: 0.0,
    }; // 5 / 10s
    let mut sw = SlidingWindow {
        limit: 5,
        window: 10.0,
        log: VecDeque::new(),
    };

    banner("Kết quả từng request (✓ cho qua, ✗ bị chặn)");
    println!(
        "{:>6} | {:^12} | {:^14}",
        "t (s)", "token bucket", "sliding window"
    );
    let mut last_t = -1.0;
    for t in times {
        let (a, b) = (tb.allow(t), sw.allow(t));
        let t_label = if t == last_t {
            "   \"".to_string()
        } else {
            format!("{t:>6.0}")
        };
        last_t = t;
        println!(
            "{:>6} | {:^12} | {:^14}",
            t_label,
            if a { "✓" } else { "✗" },
            if b { "✓" } else { "✗" }
        );
    }
    println!("\nBurst 8 request ở t=0: cả hai chỉ cho 5 qua.");
    println!("Sau đó token bucket cho qua đều theo tốc độ nạp (0.5/s); sliding window mở lại");
    println!("khi các request cũ trượt khỏi cửa sổ 10s => hành vi khác nhau quanh t=10.");
    println!("Chọn: token bucket nếu chấp nhận burst & cần rẻ; sliding window nếu cần chặt chẽ.");
}

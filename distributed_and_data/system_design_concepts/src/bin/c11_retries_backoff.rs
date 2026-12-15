//! # 11. Retry với backoff, jitter và retry budget
//!
//! Retry cứu được lỗi thoáng qua, nhưng retry bừa bãi có thể *giết* một service
//! đang yếu (retry storm). Ba lớp bảo vệ:
//!   1. **Exponential backoff**: chờ 100ms, 200ms, 400ms ... để service kịp hồi phục.
//!   2. **Jitter**: chờ ngẫu nhiên trong [0, backoff] để hàng nghìn client
//!      KHÔNG cùng retry đúng 1 thời điểm (thundering herd).
//!   3. **Retry budget**: tổng số retry bị giới hạn (vd <= 10% số request), nên
//!      khi service chết hẳn, tải khuếch đại không quá 1.1x thay vì 4x.
//!
//! Demo dùng thời gian ảo (không sleep thật).

use sysdesign::{Rng, banner};

const MAX_ATTEMPTS: u32 = 4; // 1 lần đầu + 3 retry

/// Full jitter: chờ ngẫu nhiên trong [0, min(cap, base * 2^attempt)].
fn backoff_ms(rng: &mut Rng, attempt: u32) -> u64 {
    let cap = 10_000u64;
    let exp = (100u64 << attempt).min(cap);
    rng.below(exp + 1)
}

/// Retry budget kiểu token bucket: mỗi request thường nạp 0.1 token,
/// mỗi retry tốn 1 token => retry <= ~10% request.
struct RetryBudget {
    tokens: f64,
    max: f64,
}
impl RetryBudget {
    fn on_request(&mut self) {
        self.tokens = (self.tokens + 0.1).min(self.max);
    }
    fn try_spend(&mut self) -> bool {
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Gọi 1 request tới service. `up_prob` = xác suất service trả lời OK.
fn call(rng: &mut Rng, up_prob: f64, mut budget: Option<&mut RetryBudget>) -> (bool, u32, u64) {
    let (mut attempts, mut waited) = (0, 0);
    if let Some(b) = budget.as_deref_mut() {
        b.on_request();
    }
    loop {
        attempts += 1;
        if rng.chance(up_prob) {
            return (true, attempts, waited);
        }
        if attempts >= MAX_ATTEMPTS {
            return (false, attempts, waited);
        }
        // Có budget thì phải xin phép trước khi retry.
        if let Some(b) = budget.as_deref_mut()
            && !b.try_spend() {
                return (false, attempts, waited);
            }
        waited += backoff_ms(rng, attempts); // thời gian ảo chờ trước lần thử tiếp
    }
}

fn run(label: &str, up_prob: f64, use_budget: bool) {
    let mut rng = Rng::new(1);
    let mut budget = RetryBudget {
        tokens: 10.0,
        max: 10.0,
    };
    let n = 10_000;
    let (mut total_attempts, mut ok) = (0u64, 0u64);
    for _ in 0..n {
        let b = if use_budget { Some(&mut budget) } else { None };
        let (success, attempts, _) = call(&mut rng, up_prob, b);
        total_attempts += attempts as u64;
        ok += success as u64;
    }
    println!(
        "{label:<34} thành công {:>5.1}% | tải lên service = {:.2}x",
        ok as f64 * 100.0 / n as f64,
        total_attempts as f64 / n as f64
    );
}

fn main() {
    banner("Service thỉnh thoảng lỗi (70% OK): retry giúp ích");
    run("retry không budget", 0.7, false);
    run("retry có budget", 0.7, true);
    println!("(budget đánh đổi bớt tỉ lệ thành công để lấy sự an toàn khi service sập)");

    banner("Service chết hẳn (0% OK): retry khuếch đại tải");
    run("retry không budget", 0.0, false);
    run("retry có budget", 0.0, true);
    println!(
        "\n=> Không budget: mỗi request thành 4 request => service đang chết còn bị đánh gấp 4."
    );
    println!("   Có budget: tải chỉ tăng ~1.1x, service có cơ hội hồi phục.");
}

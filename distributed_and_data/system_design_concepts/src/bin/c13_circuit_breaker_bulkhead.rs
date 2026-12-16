//! # 13. Circuit breaker & bulkhead: 1 dependency chậm không được kéo sập tất cả
//!
//! **Circuit breaker** (cầu dao) có 3 trạng thái:
//!   * `Closed`   : bình thường, gọi dependency.
//!   * `Open`     : sau nhiều lỗi liên tiếp -> từ chối ngay (fail fast), không gọi nữa,
//!                  để dependency được nghỉ và để ta không treo thread chờ timeout.
//!   * `HalfOpen` : sau 1 thời gian, cho thử 1 request. Thành công -> Closed, lỗi -> Open lại.
//!
//! **Bulkhead** (vách ngăn tàu): mỗi dependency chỉ được dùng tối đa K "slot"
//! đồng thời. Dependency chậm có thể chiếm hết slot của MÌNH, nhưng không ăn
//! hết thread pool chung.
//!
//! Dùng thời gian ảo (tick) để kết quả xác định.

use sysdesign::banner;

#[derive(Debug, PartialEq, Clone, Copy)]
enum State { Closed, Open, HalfOpen }

struct Breaker {
    state: State,
    failures: u32,
    threshold: u32,     // số lỗi liên tiếp để mở cầu dao
    opened_at: u64,
    cooldown: u64,      // bao lâu thì thử lại (HalfOpen)
}

impl Breaker {
    /// Có được phép gọi dependency tại thời điểm `now` không?
    fn allow(&mut self, now: u64) -> bool {
        match self.state {
            State::Closed | State::HalfOpen => true,
            State::Open if now - self.opened_at >= self.cooldown => {
                self.state = State::HalfOpen; // hết cooldown: cho thử 1 request
                true
            }
            State::Open => false,
        }
    }

    fn record(&mut self, now: u64, success: bool) {
        if success {
            self.failures = 0;
            self.state = State::Closed;
        } else {
            self.failures += 1;
            if self.state == State::HalfOpen || self.failures >= self.threshold {
                self.state = State::Open;
                self.opened_at = now;
            }
        }
    }
}

/// Bulkhead = giới hạn số lời gọi đồng thời tới 1 dependency.
struct Bulkhead { in_flight: usize, max: usize }
impl Bulkhead {
    fn try_acquire(&mut self) -> bool {
        if self.in_flight < self.max { self.in_flight += 1; true } else { false }
    }
}

fn main() {
    banner("Circuit breaker");
    let mut cb = Breaker { state: State::Closed, failures: 0, threshold: 3, opened_at: 0, cooldown: 5 };
    // Dependency hỏng từ t=2 đến t=11, hồi phục từ t=12.
    let dependency_up = |t: u64| !(2..12).contains(&t);

    for t in 0..16u64 {
        if cb.allow(t) {
            let ok = dependency_up(t);
            cb.record(t, ok);
            println!("t={t:>2} gọi dependency -> {:<4} | breaker: {:?}", if ok { "OK" } else { "LỖI" }, cb.state);
        } else {
            println!("t={t:>2} FAIL FAST (không gọi)   | breaker: {:?}", cb.state);
        }
    }

    banner("Bulkhead: dependency chậm chỉ chiếm slot của nó");
    let mut recs = Bulkhead { in_flight: 0, max: 3 };   // service recommendations (đang chậm)
    let mut checkout = Bulkhead { in_flight: 0, max: 10 };
    // 8 request tới recommendations, mỗi cái treo (không bao giờ xong trong demo này).
    let accepted = (0..8).filter(|_| recs.try_acquire()).count();
    println!("recommendations: nhận {accepted}/8, 5 request bị từ chối NGAY (không tốn thread)");
    println!("checkout vẫn còn {} slot trống => thanh toán không bị ảnh hưởng", checkout.max - checkout.in_flight);
    assert!(checkout.try_acquire());
}

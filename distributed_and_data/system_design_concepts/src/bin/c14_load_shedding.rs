//! # 14. Load shedding: bảo vệ checkout bằng cách bỏ widget gợi ý
//!
//! Khi quá tải, hệ thống không thể phục vụ hết. Nếu cứ nhận hết và xếp hàng,
//! latency tăng vô hạn và MỌI request đều timeout. Tốt hơn: chủ động *từ chối*
//! phần không quan trọng để phần quan trọng vẫn chạy.
//!
//! Mô phỏng theo tick: mỗi tick đến 100 request (30 checkout + 70 recommendations),
//! nhưng server chỉ xử lý được 60 request/tick.

use sysdesign::{banner, Rng};

#[derive(Clone, Copy, PartialEq)]
enum Kind { Checkout, Recommendation }

const CAPACITY: usize = 60;

fn tick_requests(rng: &mut Rng) -> Vec<Kind> {
    let mut v: Vec<Kind> = (0..30).map(|_| Kind::Checkout).collect();
    v.extend((0..70).map(|_| Kind::Recommendation));
    // Xáo trộn thứ tự đến (Fisher-Yates).
    for i in (1..v.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        v.swap(i, j);
    }
    v
}

fn main() {
    let mut rng = Rng::new(3);
    let ticks = 100;

    banner("Không shedding: xử lý theo thứ tự đến, quá tải thì rớt ngẫu nhiên");
    let mut ok_checkout = 0;
    for _ in 0..ticks {
        let reqs = tick_requests(&mut rng);
        // Chỉ CAPACITY request đầu kịp xử lý; phần còn lại timeout, không phân biệt loại.
        ok_checkout += reqs.iter().take(CAPACITY).filter(|k| **k == Kind::Checkout).count();
    }
    println!("Checkout thành công: {} / {}  ({:.0}%)", ok_checkout, ticks * 30, ok_checkout as f64 * 100.0 / (ticks * 30) as f64);

    banner("Có shedding theo ưu tiên: bỏ Recommendation trước");
    let mut ok_checkout = 0;
    let mut ok_rec = 0;
    for _ in 0..ticks {
        let mut reqs = tick_requests(&mut rng);
        // Sắp xếp ổn định: Checkout (ưu tiên cao) lên trước, rồi lấy CAPACITY cái đầu.
        reqs.sort_by_key(|k| if *k == Kind::Checkout { 0 } else { 1 });
        for k in reqs.iter().take(CAPACITY) {
            if *k == Kind::Checkout { ok_checkout += 1 } else { ok_rec += 1 }
        }
    }
    println!("Checkout thành công: {} / {}  ({:.0}%)", ok_checkout, ticks * 30, ok_checkout as f64 * 100.0 / (ticks * 30) as f64);
    println!("Recommendation phục vụ được: {} / {} (bị hy sinh có chủ đích)", ok_rec, ticks * 70);
    println!("\nThực tế: shed ở cửa vào (trả 503 + Retry-After), dựa trên ưu tiên, độ dài hàng đợi hoặc CPU.");
}

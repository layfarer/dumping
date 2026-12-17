//! # 16. At-least-once delivery + dedupe = "exactly once" (theo nghĩa thực tế)
//!
//! Mạng không đáng tin, nên broker chỉ có thể chọn:
//!   * at-most-once : gửi 1 lần, mất thì thôi         (có thể MẤT message)
//!   * at-least-once: gửi lại tới khi nhận được ack   (có thể TRÙNG message)
//!   * exactly-once : về mặt vận chuyển là bất khả thi.
//!
//! "Exactly once" thực chất = at-least-once + consumer **idempotent** (dedupe theo
//! message id) => *hiệu ứng* chỉ xảy ra một lần dù message đến nhiều lần.
//!
//! Mô phỏng: consumer xử lý message nhưng ack bị mất => broker gửi lại.

use std::collections::HashSet;
use sysdesign::{Rng, banner};

struct Message {
    id: u64,
    amount: i64,
}

/// Broker gửi mỗi message cho tới khi nhận được ack. Ack bị mất với xác suất 50%.
fn deliver_all(msgs: &[Message], rng: &mut Rng, mut consume: impl FnMut(&Message)) -> usize {
    let mut deliveries = 0;
    for m in msgs {
        loop {
            deliveries += 1;
            consume(m); // consumer đã xử lý xong...
            if !rng.chance(0.5) {
                break;
            } // ...nhưng ack có thể thất lạc -> broker gửi lại
        }
    }
    deliveries
}

fn main() {
    let msgs: Vec<Message> = (1..=5).map(|id| Message { id, amount: 100 }).collect();

    banner("At-least-once, consumer KHÔNG dedupe");
    let mut balance = 0;
    let d = deliver_all(&msgs, &mut Rng::new(5), |m| balance += m.amount);
    println!("5 message, {d} lần giao. Số dư = {balance} (đúng ra 500)  <- cộng trùng!");

    banner("At-least-once + dedupe theo message id");
    let mut balance = 0;
    let mut seen: HashSet<u64> = HashSet::new();
    let d = deliver_all(&msgs, &mut Rng::new(5), |m| {
        // `insert` trả về false nếu id đã có => bỏ qua bản trùng.
        if seen.insert(m.id) {
            balance += m.amount;
        }
    });
    println!("5 message, {d} lần giao. Số dư = {balance}  <- đúng 500, hiệu ứng chỉ 1 lần.");

    println!("\nLưu ý: tập `seen` và việc cập nhật `balance` phải nằm trong CÙNG 1 transaction,");
    println!("nếu không crash giữa chừng vẫn gây lỗi (xem bin c19 về outbox).");
}

//! # 12. Idempotency key: retry an toàn khi liên quan tới tiền
//!
//! Vấn đề: client gửi "trừ 100$", server trừ tiền xong nhưng response bị mất
//! (timeout). Client không biết đã thành công hay chưa => retry => bị trừ 2 lần.
//!
//! Giải pháp: client sinh 1 `Idempotency-Key` duy nhất cho mỗi *ý định* thanh toán
//! và gửi kèm MỌI lần retry. Server lưu key -> kết quả. Thấy key đã có thì trả lại
//! kết quả cũ, không thực hiện lại.

use std::collections::HashMap;
use sysdesign::banner;

struct PaymentServer {
    balance: i64,
    /// key -> mã giao dịch đã tạo (kết quả của lần xử lý đầu tiên)
    processed: HashMap<String, u64>,
    next_tx: u64,
}

impl PaymentServer {
    fn new() -> Self { PaymentServer { balance: 1000, processed: HashMap::new(), next_tx: 1 } }

    /// Phiên bản ngây thơ: mỗi lần gọi là 1 lần trừ tiền.
    fn charge_naive(&mut self, amount: i64) -> u64 {
        self.balance -= amount;
        self.next_tx += 1;
        self.next_tx - 1
    }

    /// Phiên bản idempotent: cùng key => cùng kết quả, chỉ trừ tiền 1 lần.
    fn charge(&mut self, key: &str, amount: i64) -> u64 {
        if let Some(tx) = self.processed.get(key) {
            println!("   (server) key '{key}' đã xử lý -> trả lại tx cũ #{tx}, KHÔNG trừ thêm");
            return *tx;
        }
        self.balance -= amount;
        let tx = self.next_tx;
        self.next_tx += 1;
        self.processed.insert(key.to_string(), tx);
        tx
    }
}

fn main() {
    banner("Không idempotency: retry => trừ tiền 2 lần");
    let mut s = PaymentServer::new();
    let _lost_response = s.charge_naive(100); // server đã trừ, nhưng client không nhận được phản hồi
    println!("Client timeout, retry...");
    let _ = s.charge_naive(100);
    println!("Số dư: {} (đáng lẽ 900)  <- bị trừ 2 lần!", s.balance);

    banner("Có idempotency key");
    let mut s = PaymentServer::new();
    let key = "order-42-payment"; // sinh MỘT lần cho mỗi ý định thanh toán
    let _lost_response = s.charge(key, 100);
    println!("Client timeout, retry với CÙNG key...");
    let tx = s.charge(key, 100);
    println!("Giao dịch #{tx}. Số dư: {} (đúng 900)", s.balance);

    println!("\nLưu ý thực tế: lưu key kèm TTL, kiểm tra + ghi phải atomic (unique constraint),");
    println!("và nếu cùng key nhưng khác payload thì trả lỗi thay vì lặng lẽ chấp nhận.");
}

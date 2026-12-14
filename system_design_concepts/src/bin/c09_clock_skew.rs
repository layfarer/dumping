//! # 09. Clock skew: vì sao timestamp không quyết định được ghi nào đến sau
//!
//! Đồng hồ của các máy lệch nhau (NTP chỉ giảm chứ không xóa lệch). Nếu dùng
//! "last-write-wins theo timestamp", ghi *thật sự* đến sau có thể bị thua
//! chỉ vì đồng hồ máy đó chạy chậm.
//!
//! Giải pháp: **logical clock** (Lamport). Không đo thời gian thật mà đếm
//! sự kiện: khi gửi kèm số đếm; khi nhận, đặt `clock = max(local, received) + 1`.
//! Nếu A -> B (A xảy ra trước và B biết) thì ts(A) < ts(B), bất kể đồng hồ vật lý.

use sysdesign::banner;

/// Đồng hồ vật lý của 1 máy = thời gian thật + độ lệch.
struct PhysicalClock { skew_ms: i64 }
impl PhysicalClock {
    fn now(&self, real_ms: i64) -> i64 { real_ms + self.skew_ms }
}

/// Đồng hồ Lamport.
struct Lamport(u64);
impl Lamport {
    fn tick(&mut self) -> u64 { self.0 += 1; self.0 }          // sự kiện cục bộ / gửi
    fn receive(&mut self, remote: u64) -> u64 {                  // nhận message
        self.0 = self.0.max(remote) + 1;
        self.0
    }
}

fn main() {
    banner("LWW dùng timestamp vật lý");
    // Máy A nhanh +500ms, máy B chính xác.
    let a = PhysicalClock { skew_ms: 500 };
    let b = PhysicalClock { skew_ms: 0 };

    // t=1000 (thời gian THẬT): A ghi x = "A". Sau đó t=1200: B đọc thấy "A", rồi ghi x = "B".
    // Về nhân quả, B ghi SAU và phải thắng.
    let ts_a = a.now(1000); // 1500
    let ts_b = b.now(1200); // 1200
    println!("A ghi lúc thật t=1000, timestamp = {ts_a}");
    println!("B ghi lúc thật t=1200 (sau A), timestamp = {ts_b}");
    let winner = if ts_a > ts_b { "A" } else { "B" };
    println!("LWW chọn: {winner}  <- SAI! Ghi sau của B bị bản cũ của A đè.");

    banner("Lamport clock giữ đúng quan hệ nhân quả");
    let mut la = Lamport(0);
    let mut lb = Lamport(0);
    let ts_a = la.tick();             // A ghi, gửi kèm ts_a cho B
    let _ = lb.receive(ts_a);         // B nhận (B biết A đã ghi)
    let ts_b = lb.tick();             // B ghi sau
    println!("A ghi: lamport = {ts_a}");
    println!("B ghi sau khi thấy A: lamport = {ts_b}");
    println!("ts_b > ts_a ? {}  <- nhân quả được bảo toàn.", ts_b > ts_a);

    println!("\nLưu ý: Lamport không phân biệt được 2 sự kiện ĐỒNG THỜI (cần vector clock),");
    println!("còn Google Spanner dùng TrueTime (chặn khoảng bất định của đồng hồ) để giải quyết.");
}

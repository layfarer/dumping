//! # 15. Fencing token: chặn leader cũ không biết mình đã bị thay
//!
//! Kịch bản kinh điển (Martin Kleppmann):
//!   1. Client A lấy lock (lease) để ghi vào storage.
//!   2. A bị treo (GC pause / mạng lag) lâu hơn thời hạn lease.
//!   3. Lease hết hạn, client B lấy lock và ghi.
//!   4. A tỉnh dậy, vẫn NGHĨ mình giữ lock, ghi đè lên dữ liệu của B => hỏng dữ liệu.
//!
//! Giải pháp: lock service phát kèm **token tăng dần** mỗi lần cấp lock. Storage nhớ
//! token lớn nhất đã thấy và TỪ CHỐI mọi request mang token nhỏ hơn.

use sysdesign::banner;

struct LockService {
    next_token: u64,
}
impl LockService {
    fn acquire(&mut self) -> u64 {
        self.next_token += 1;
        self.next_token
    }
}

/// Storage không biết gì về lock, chỉ so sánh token.
struct Storage {
    data: String,
    max_token_seen: u64,
    fencing: bool,
}
impl Storage {
    fn write(&mut self, who: &str, token: u64, value: &str) {
        if self.fencing && token < self.max_token_seen {
            println!(
                "  {who} (token {token}) bị TỪ CHỐI: đã thấy token {}",
                self.max_token_seen
            );
            return;
        }
        self.max_token_seen = self.max_token_seen.max(token);
        self.data = value.to_string();
        println!("  {who} (token {token}) ghi: '{value}'");
    }
}

fn scenario(fencing: bool) {
    let mut locks = LockService { next_token: 0 };
    let mut st = Storage {
        data: String::new(),
        max_token_seen: 0,
        fencing,
    };

    let token_a = locks.acquire(); // A lấy lock, token = 1
    // ... A bị pause dài, lease hết hạn ...
    let token_b = locks.acquire(); // B lấy lock, token = 2
    st.write("B", token_b, "dữ liệu đúng của B");
    // A tỉnh dậy, vẫn tưởng mình là leader:
    st.write("A", token_a, "dữ liệu CŨ của A");
    println!("  => Giá trị cuối: '{}'", st.data);
}

fn main() {
    banner("Không có fencing");
    scenario(false);
    banner("Có fencing token");
    scenario(true);
    println!(
        "\nKhông thể chỉ dựa vào việc 'client tự kiểm tra lock còn hạn' vì kiểm tra và ghi không atomic."
    );
    println!(
        "Token phải được kiểm tra ở phía TÀI NGUYÊN (storage) – nơi duy nhất có quyền quyết định cuối."
    );
}

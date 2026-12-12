//! # 03. Replication lag: vì sao user không thấy comment vừa đăng
//!
//! Kịch bản: user đăng comment -> ghi vào *leader*. Trang tải lại -> đọc từ
//! *follower* chưa kịp nhận => comment "biến mất". Người dùng tưởng bị lỗi.
//!
//! Giải pháp: **read-your-writes consistency**. Có nhiều cách. Demo này dùng
//! cách "nhớ version": client giữ version của lần ghi cuối, chỉ đọc từ replica
//! đã đạt version đó, nếu chưa thì đọc từ leader.

use std::collections::VecDeque;
use sysdesign::banner;

#[derive(Default)]
struct Replica {
    comments: Vec<String>,
    applied_version: u64, // số thao tác đã áp dụng
}

struct Cluster {
    leader: Replica,
    follower: Replica,
    /// Hàng đợi log chưa kịp gửi sang follower => đây chính là "lag".
    pending: VecDeque<String>,
}

impl Cluster {
    fn write(&mut self, c: &str) -> u64 {
        self.leader.comments.push(c.to_string());
        self.leader.applied_version += 1;
        self.pending.push_back(c.to_string());
        self.leader.applied_version // trả version để client ghi nhớ
    }

    /// Mô phỏng replication chạy: áp dụng `n` bản ghi trong hàng đợi.
    fn replicate(&mut self, n: usize) {
        for _ in 0..n {
            if let Some(c) = self.pending.pop_front() {
                self.follower.comments.push(c);
                self.follower.applied_version += 1;
            }
        }
    }

    /// Đọc có kiểm tra version: follower đủ mới thì dùng, không thì về leader.
    fn read_your_writes(&self, min_version: u64) -> (&'static str, &Vec<String>) {
        if self.follower.applied_version >= min_version {
            ("follower", &self.follower.comments)
        } else {
            ("leader", &self.leader.comments)
        }
    }
}

fn main() {
    let mut c = Cluster {
        leader: Replica::default(),
        follower: Replica::default(),
        pending: VecDeque::new(),
    };

    banner("Đọc ngây thơ từ follower");
    let my_version = c.write("Bài hay quá!");
    println!("User vừa đăng comment (version {my_version}).");
    println!(
        "Reload trang, đọc từ follower: {:?}  <- comment mất tiêu!",
        c.follower.comments
    );

    banner("Read-your-writes: nhớ version của chính mình");
    let (src, data) = c.read_your_writes(my_version);
    println!(
        "Follower mới ở version {}, cần >= {my_version} => đọc từ {src}: {:?}",
        c.follower.applied_version, data
    );

    c.replicate(1); // lag đã hết
    let (src, data) = c.read_your_writes(my_version);
    println!("Sau khi replicate xong, đọc từ {src}: {:?}", data);
    println!("\n=> Các cách khác: đọc leader trong N giây sau khi ghi, sticky session,");
    println!("   hoặc monotonic reads (luôn đọc cùng 1 replica).");
}

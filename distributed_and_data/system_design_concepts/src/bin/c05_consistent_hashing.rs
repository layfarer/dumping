//! # 05. Consistent hashing: thêm server mà không xáo trộn toàn bộ dữ liệu
//!
//! Cách ngây thơ: `server = hash(key) % N`. Khi N đổi từ 4 -> 5, gần như MỌI
//! key đổi server => cache miss hàng loạt / phải di chuyển gần hết dữ liệu.
//!
//! Consistent hashing: đặt server và key lên cùng 1 vòng hash. Key thuộc về
//! server đầu tiên gặp khi đi theo chiều kim đồng hồ. Thêm server chỉ "cướp"
//! một đoạn vòng của hàng xóm => chỉ ~1/N key di chuyển.
//!
//! *Virtual nodes*: mỗi server xuất hiện nhiều điểm trên vòng để chia đều hơn.

use std::collections::BTreeMap;
use sysdesign::{banner, fnv1a};

struct Ring {
    ring: BTreeMap<u64, String>, // vị trí trên vòng -> tên server
    vnodes: usize,
}

impl Ring {
    fn new(vnodes: usize) -> Self {
        Ring {
            ring: BTreeMap::new(),
            vnodes,
        }
    }

    fn add(&mut self, server: &str) {
        for v in 0..self.vnodes {
            self.ring
                .insert(fnv1a(&format!("{server}#{v}")), server.to_string());
        }
    }

    fn lookup(&self, key: &str) -> &str {
        let h = fnv1a(key);
        // Tìm điểm đầu tiên >= h; nếu hết vòng thì quay về điểm nhỏ nhất.
        self.ring
            .range(h..)
            .next()
            .or_else(|| self.ring.iter().next())
            .map(|(_, s)| s.as_str())
            .unwrap()
    }
}

fn main() {
    let keys: Vec<String> = (0..10_000).map(|i| format!("key{i}")).collect();

    banner("Cách ngây thơ: hash % N");
    let before: Vec<u64> = keys.iter().map(|k| fnv1a(k) % 4).collect();
    let after: Vec<u64> = keys.iter().map(|k| fnv1a(k) % 5).collect();
    let moved = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!(
        "4 -> 5 server: {} / {} key đổi chỗ ({:.1}%)",
        moved,
        keys.len(),
        moved as f64 * 100.0 / keys.len() as f64
    );

    banner("Consistent hashing (150 vnode / server)");
    let mut ring = Ring::new(150);
    for s in ["s1", "s2", "s3", "s4"] {
        ring.add(s);
    }
    let before: Vec<String> = keys.iter().map(|k| ring.lookup(k).to_string()).collect();
    ring.add("s5"); // thêm server thứ 5
    let after: Vec<String> = keys.iter().map(|k| ring.lookup(k).to_string()).collect();
    let moved = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!(
        "4 -> 5 server: {} / {} key đổi chỗ ({:.1}%)",
        moved,
        keys.len(),
        moved as f64 * 100.0 / keys.len() as f64
    );
    println!("(lý tưởng = 1/5 = 20%, và các key đổi chỗ đều chuyển sang s5)");
    let all_to_s5 = before
        .iter()
        .zip(&after)
        .filter(|(a, b)| a != b)
        .all(|(_, b)| b == "s5");
    println!("Mọi key di chuyển đều sang s5? {all_to_s5}");
}

//! # 17. Ordering: đảm bảo theo partition, hiếm khi toàn cục
//!
//! Topic được chia thành nhiều partition để mở rộng. Mỗi partition là 1 log
//! có thứ tự chặt. Nhưng giữa các partition KHÔNG có thứ tự nào cả.
//!
//! Quy tắc thực hành: chọn **partition key** = thực thể cần giữ thứ tự (user_id,
//! order_id). Mọi event cùng key vào cùng partition => đúng thứ tự cho thực thể đó.
//! Thứ tự "toàn cục" chỉ đạt được bằng 1 partition => không scale.

use std::collections::VecDeque;
use sysdesign::{banner, fnv1a};

const PARTITIONS: usize = 3;

fn main() {
    // Chuỗi event theo thời gian thực (thứ tự gửi của producer).
    let events = [
        ("alice", "tạo đơn"),
        ("bob", "tạo đơn"),
        ("alice", "thanh toán"),
        ("carol", "tạo đơn"),
        ("bob", "thanh toán"),
        ("alice", "giao hàng"),
        ("carol", "thanh toán"),
        ("bob", "giao hàng"),
    ];

    // Producer: partition = hash(key) % P.
    let mut parts: Vec<VecDeque<(usize, &str, &str)>> = vec![VecDeque::new(); PARTITIONS];
    for (seq, (user, action)) in events.iter().enumerate() {
        let p = (fnv1a(user) % PARTITIONS as u64) as usize;
        parts[p].push_back((seq, user, action));
    }

    banner("Nội dung từng partition (seq = thứ tự gửi toàn cục)");
    for (i, p) in parts.iter().enumerate() {
        println!(
            "partition {i}: {:?}",
            p.iter()
                .map(|(s, u, a)| format!("#{s} {u}:{a}"))
                .collect::<Vec<_>>()
        );
    }

    banner("Consumer đọc xen kẽ các partition (round-robin)");
    let mut order = vec![];
    while parts.iter().any(|p| !p.is_empty()) {
        for p in parts.iter_mut() {
            if let Some(e) = p.pop_front() {
                order.push(e);
            }
        }
    }
    for (seq, u, a) in &order {
        println!("  #{seq} {u}: {a}");
    }

    // Kiểm tra: với MỖI user, thứ tự seq có tăng dần không?
    let per_key_ok = ["alice", "bob", "carol"].iter().all(|u| {
        let seqs: Vec<usize> = order
            .iter()
            .filter(|(_, x, _)| x == u)
            .map(|(s, _, _)| *s)
            .collect();
        seqs.windows(2).all(|w| w[0] < w[1])
    });
    let global_ok = order.windows(2).all(|w| w[0].0 < w[1].0);
    println!("\nThứ tự đúng theo từng user? {per_key_ok}");
    println!("Thứ tự đúng toàn cục?       {global_ok}  <- thường là false khi có nhiều partition");
}

//! # 02. Replication: leader-follower, multi-leader, leaderless
//!
//! | Mô hình        | Ai nhận ghi?      | Từ bỏ điều gì?                                      |
//! |----------------|-------------------|-----------------------------------------------------|
//! | Leader-follower| 1 leader          | Leader chết = gián đoạn ghi. Follower đọc có thể cũ |
//! | Multi-leader   | Nhiều leader      | Phải giải quyết *xung đột ghi*                      |
//! | Leaderless     | Bất kỳ node nào   | Không có thứ tự ghi. Cần quorum + repair            |
//!
//! Demo mô phỏng mỗi mô hình ở mức tối thiểu để thấy "cái giá" của nó.

use std::collections::HashMap;
use sysdesign::banner;

type Store = HashMap<&'static str, (u64, &'static str)>; // key -> (timestamp, value)

fn main() {
    banner("1) Leader-follower: ghi 1 chỗ, sao chép bất đồng bộ");
    let mut leader: Store = HashMap::new();
    let mut follower: Store = HashMap::new();
    leader.insert("x", (1, "A")); // ghi xong, trả về OK cho client ngay
    println!("  leader   x = {:?}", leader.get("x"));
    println!(
        "  follower x = {:?}   <- chưa nhận kịp (replication lag)",
        follower.get("x")
    );
    follower.extend(leader.clone()); // sau đó replicate xong
    println!("  Từ bỏ: tính nhất quán tức thời khi đọc từ follower.");

    banner("2) Multi-leader: 2 leader ghi cùng key => XUNG ĐỘT");
    let mut dc_sg: Store = HashMap::new(); // leader ở Singapore
    let mut dc_us: Store = HashMap::new(); // leader ở Mỹ
    dc_sg.insert("title", (100, "Bản của SG"));
    dc_us.insert("title", (105, "Bản của US")); // ghi đồng thời, chưa biết nhau
    println!("  SG thấy : {:?}", dc_sg["title"]);
    println!("  US thấy : {:?}", dc_us["title"]);
    // Khi đồng bộ, phải chọn 1 chiến lược. Ở đây: last-write-wins (LWW).
    let winner = if dc_sg["title"].0 > dc_us["title"].0 {
        dc_sg["title"]
    } else {
        dc_us["title"]
    };
    println!("  LWW chọn: {:?}  <- bản kia bị MẤT lặng lẽ!", winner);
    println!("  Từ bỏ: tính đơn giản. Phải có conflict resolution (LWW, CRDT, merge tay).");

    banner("3) Leaderless (kiểu Dynamo/Cassandra): ghi lên nhiều node, đọc lấy bản mới nhất");
    let mut nodes: Vec<Store> = vec![HashMap::new(); 3];
    // Ghi version 2 nhưng node #2 đang down nên chỉ 2/3 node nhận (W=2).
    for n in nodes.iter_mut().take(2) {
        n.insert("k", (2, "mới"));
    }
    nodes[2].insert("k", (1, "cũ")); // node #2 giữ bản cũ
    // Đọc từ cả 3 node (R=3), lấy bản có timestamp lớn nhất.
    let latest = *nodes
        .iter()
        .filter_map(|n| n.get("k"))
        .max_by_key(|(ts, _)| *ts)
        .unwrap();
    println!("  Đọc tất cả node, chọn bản mới nhất: {:?}", latest);
    // Read repair: sửa node lạc hậu.
    nodes[2].insert("k", latest);
    println!("  Read repair đã cập nhật node #2 -> {:?}", nodes[2]["k"]);
    println!("  Từ bỏ: không có 1 thứ tự ghi duy nhất. Dựa vào quorum + repair.");
}

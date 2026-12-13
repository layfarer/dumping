//! # 08. Consensus (Raft): bầu leader, và vì sao cluster có 3 hoặc 5 node
//!
//! Raft: mỗi node có `term` (nhiệm kỳ). Khi không nghe thấy leader trong
//! một khoảng timeout (ngẫu nhiên), node trở thành *candidate*: tăng term,
//! tự bầu cho mình, xin phiếu từ các node khác. Ai được **đa số** (> N/2)
//! thì thành leader. Mỗi node chỉ bỏ 1 phiếu / term => không thể có 2 leader
//! cùng term.
//!
//! Vì sao 3 hoặc 5 (số lẻ)? Cần đa số = N/2 + 1. Chịu được f node chết
//! khi N = 2f + 1. Thêm node chẵn không tăng khả năng chịu lỗi.
//!
//! Đây là mô phỏng rút gọn (chỉ phần bầu cử, không có log replication).

use sysdesign::banner;

#[derive(Clone)]
struct Node {
    id: usize,
    alive: bool,
    term: u64,
    voted_for: Option<usize>, // phiếu của term hiện tại
    election_timeout: u32,    // node có timeout nhỏ nhất sẽ ứng cử trước
}

/// `candidate` xin phiếu. Trả về true nếu thắng đa số.
fn run_election(nodes: &mut Vec<Node>, candidate: usize) -> bool {
    let new_term = nodes[candidate].term + 1;
    nodes[candidate].term = new_term;
    nodes[candidate].voted_for = Some(candidate);
    let mut votes = 1; // phiếu của chính mình

    for i in 0..nodes.len() {
        if i == candidate || !nodes[i].alive {
            continue; // node chết thì không trả lời
        }
        // Thấy term cao hơn => cập nhật term, xóa phiếu cũ.
        if new_term > nodes[i].term {
            nodes[i].term = new_term;
            nodes[i].voted_for = None;
        }
        // Chỉ bỏ phiếu nếu chưa bỏ cho ai trong term này.
        if nodes[i].term == new_term && nodes[i].voted_for.is_none() {
            nodes[i].voted_for = Some(candidate);
            votes += 1;
        }
    }
    let majority = nodes.len() / 2 + 1;
    println!(
        "  node {candidate} ứng cử term {new_term}: {votes}/{} phiếu (cần {majority})",
        nodes.len()
    );
    votes >= majority
}

/// Chọn candidate = node còn sống có timeout nhỏ nhất.
fn elect(nodes: &mut Vec<Node>) -> Option<usize> {
    let cand = nodes
        .iter()
        .filter(|n| n.alive)
        .min_by_key(|n| n.election_timeout)?
        .id;
    if run_election(nodes, cand) {
        Some(cand)
    } else {
        None
    }
}

fn main() {
    banner("Bầu leader trong cluster 5 node");
    let timeouts = [150, 210, 180, 250, 300]; // timeout ngẫu nhiên của từng node
    let mut nodes: Vec<Node> = (0..5)
        .map(|i| Node {
            id: i,
            alive: true,
            term: 0,
            voted_for: None,
            election_timeout: timeouts[i],
        })
        .collect();

    let leader = elect(&mut nodes).unwrap();
    println!("  => Leader: node {leader}");

    banner("Leader chết -> bầu lại (còn 4/5 node)");
    nodes[leader].alive = false;
    let leader2 = elect(&mut nodes).unwrap();
    println!("  => Leader mới: node {leader2}");

    banner("Chết thêm 2 node -> còn 2/5, mất đa số");
    let others: Vec<usize> = nodes
        .iter()
        .filter(|n| n.alive && n.id != leader2)
        .map(|n| n.id)
        .take(2)
        .collect();
    for o in others {
        nodes[o].alive = false;
    }
    match elect(&mut nodes) {
        Some(l) => println!("  => Leader: {l}"),
        None => {
            println!("  => KHÔNG bầu được leader: cluster ngừng nhận ghi để giữ tính đúng đắn.")
        }
    }

    banner("Vì sao 3 hoặc 5 node?");
    println!("{:<6} {:<10} {}", "N", "đa số", "chịu được mấy node chết");
    for n in 1..=7usize {
        let majority = n / 2 + 1;
        println!(
            "{:<6} {:<10} {}{}",
            n,
            majority,
            n - majority,
            if n % 2 == 0 {
                "   <- chịu lỗi y như N-1 nhưng tốn thêm 1 node"
            } else {
                ""
            }
        );
    }
}

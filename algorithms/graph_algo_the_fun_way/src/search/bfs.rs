use std::collections::VecDeque;

use crate::graph::{Graph, NodeId};

#[must_use]
pub fn bfs<G: Graph>(graph: &G, start: NodeId) -> Vec<NodeId> {
    if start >= graph.num_nodes() {
        return Vec::new();
    }

    let mut visited = vec![false; graph.num_nodes()];
    let mut queue = VecDeque::from([start]);
    let mut order = Vec::new();
    visited[start] = true;

    while let Some(u) = queue.pop_front() {
        order.push(u);
        for (v, _) in graph.neighbors(u) {
            if !std::mem::replace(&mut visited[v], true) {
                queue.push_back(v);
            }
        }
    }

    order
}

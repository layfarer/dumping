use std::collections::VecDeque;

use crate::graph::{Graph, NodeId};

/// Return the node reachable from `start` in BFS visit order.
/// Empty if `start` is out of range.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
#[must_use]
pub fn bfs<G: Graph>(graph: &G, start: NodeId) -> Vec<NodeId> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut order = Vec::new();
    if start < seen.len() {
        traverse(
            graph,
            start,
            &mut seen,
            &mut |node| order.push(node),
            &mut |_, _| {},
        );
    }
    order
}

/// Return the predecessor array of the BFS forest over the whole graph.
/// Roots have `None`.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
#[must_use]
pub fn bfs_all<G: Graph>(graph: &G) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];

    for node in 0..graph.num_nodes() {
        if !seen[node] {
            traverse(graph, node, &mut seen, &mut |_| {}, &mut |from, to| {
                last[to] = Some(from);
            });
        }
    }
    last
}

/// Return the predecessor array of the BFS tree rooted at `start`.
/// Every entry is `None` if `start` is out of range.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
#[must_use]
pub fn bfs_path<G: Graph>(graph: &G, start: NodeId) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];
    if start < seen.len() {
        traverse(graph, start, &mut seen, &mut |_| {}, &mut |from, to| {
            last[to] = Some(from)
        });
    }
    last
}

/// Queue-based BFS, `start` must be in range and unvisited.
/// `on_visit` runs when a node is visited.
/// `on_tree_edge(from, to)` runs when `to` is first discovered.
fn traverse<G: Graph>(
    graph: &G,
    start: NodeId,
    seen: &mut [bool],
    on_visit: &mut impl FnMut(NodeId),
    on_tree_edge: &mut impl FnMut(NodeId, NodeId),
) {
    let mut queue = VecDeque::from([start]);
    seen[start] = true;

    while let Some(node) = queue.pop_front() {
        on_visit(node);
        for (neighbor, _) in graph.neighbors(node) {
            // Mark on enqueue, not when popped.
            if !std::mem::replace(&mut seen[neighbor], true) {
                on_tree_edge(node, neighbor);
                queue.push_back(neighbor);
            }
        }
    }
}

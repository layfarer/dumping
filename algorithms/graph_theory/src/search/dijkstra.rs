use std::collections::BinaryHeap;

use crate::{
    graph::{Graph, NodeId},
    min_heap::MinEntry,
};

/// Result of a single-source shortest path search.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortestPaths {
    /// Cost from the start, `None` if unreachable.
    pub dist: Vec<Option<f64>>,
    /// Predecessor array, usable with `reconstruct_path`.
    pub last: Vec<Option<NodeId>>,
}

/// Dijkstra with a binary heap, O((V + E) log V) on adjacency lists.
/// Every entry is `None` if `start` is out of range.
///
/// # Panics
/// Panics if an examined edge has a negative or NaN weight.
#[must_use]
pub fn dijkstra<G>(graph: &G, start: NodeId) -> ShortestPaths
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    let mut dist = vec![None; n];
    let mut last = vec![None; n];
    let mut heap = BinaryHeap::new();

    if start < n {
        dist[start] = Some(0.0);
        heap.push(MinEntry {
            cost: 0.0,
            node: start,
        });
    }

    while let Some(MinEntry { cost, node }) = heap.pop() {
        // Skip outdated entries: a cheaper one was already processed
        if dist[node].is_some_and(|best| cost > best) {
            continue;
        }

        for (next, &weight) in graph.neighbors(node) {
            let weight: f64 = weight.into();
            assert!(weight >= 0.0, "Dijkstra needs non-negative weights");

            let candidate = cost + weight;
            if dist[next].is_none_or(|best| candidate < best) {
                dist[next] = Some(candidate);
                last[next] = Some(node);
                heap.push(MinEntry {
                    cost: candidate,
                    node: next,
                });
            }
        }
    }

    ShortestPaths { dist, last }
}

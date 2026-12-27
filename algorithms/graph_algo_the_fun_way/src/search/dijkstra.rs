use std::{cmp::Ordering, collections::BinaryHeap};

use crate::graph::{Graph, NodeId};

/// Result of single-source shortest path search.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortestPaths {
    /// Cost from the start, `None` if unreachable.
    pub dist: Vec<Option<f64>>,
    /// Predecessor array, usable with `reconstruct_path`.
    pub last: Vec<Option<NodeId>>,
}

/// Heap entry ordered so that `BinaryHeap` pops the smallest cost first.
#[derive(Debug)]
pub(crate) struct Entry {
    pub(crate) cost: f64,
    pub(crate) node: NodeId,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed operands turn the max-heap into a min-heap
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Entry {}

/// Dijkstra with a binary heap on adj list.
/// Every entry is `None` if `start` is out of range.
/// Complexity: O((V + E) log V) time and O(V + E) space for adjacency-list graphs.
///
/// # Panics
/// Panic if an examined edge has a negative or NaN weight.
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
        heap.push(Entry {
            cost: 0.0,
            node: start,
        });
    }

    while let Some(Entry { cost, node }) = heap.pop() {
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
                heap.push(Entry {
                    cost: candidate,
                    node: next,
                });
            }
        }
    }

    ShortestPaths { dist, last }
}

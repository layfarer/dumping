//! Bitmask dynamic programming, O(2^V * V) time and O(2^V) memory.

use crate::graph::{Graph, NodeId};

const MAX_NODES: usize = 24;

/// A path visiting every node exactly once.
///
/// # Panics
/// Panics if the graph has more than 24 nodes.
#[must_use]
pub fn hamiltonian_path<G: Graph>(graph: &G) -> Option<Vec<NodeId>> {
    search(graph, false)
}

/// A cycle visiting every node once, with the start repeated at the end.
/// On an undirected graph with 2 nodes, the single edge is used both ways.
///
/// # Panics
/// Panics if the graph has more than 24 nodes.
#[must_use]
pub fn hamiltonian_cycle<G: Graph>(graph: &G) -> Option<Vec<NodeId>> {
    search(graph, true)
}

fn search<G: Graph>(graph: &G, cycle: bool) -> Option<Vec<NodeId>> {
    let n = graph.num_nodes();
    assert!(n <= MAX_NODES, "too many nodes for bitmask DP");
    if n == 0 {
        return Some(Vec::new());
    }

    // incoming[v]: bit `u` is set if there is an edge u -> v
    let mut incoming = vec![0_u32; n];
    for from in 0..n {
        for (to, _) in graph.neighbors(from) {
            incoming[to] |= 1 << from;
        }
    }

    // ends[mask]: nodes where a path through exactly `mask` can finish.
    // A cycle can be assumed to start at node 0.
    let full = (1_usize << n) - 1;
    let mut ends = vec![0_u32; full + 1];
    for v in 0..if cycle { 1 } else { n } {
        ends[1 << v] = 1 << v;
    }
    for mask in 1..=full {
        for v in 0..n {
            if mask & (1 << v) != 0 && ends[mask ^ (1 << v)] & incoming[v] != 0 {
                ends[mask] |= 1 << v;
            }
        }
    }

    // For a cycle the last node must lead back to node 0
    let last = ends[full] & if cycle { incoming[0] } else { u32::MAX };
    if last == 0 {
        return None;
    }

    // Walk backwards, picking any valid predecessor
    let mut node = last.trailing_zeros() as usize;
    let mut mask = full;
    let mut path = vec![node];
    while mask.count_ones() > 1 {
        mask ^= 1 << node;
        node = (ends[mask] & incoming[node]).trailing_zeros() as usize;
        path.push(node);
    }
    path.reverse();
    if cycle {
        path.push(0);
    }
    Some(path)
}

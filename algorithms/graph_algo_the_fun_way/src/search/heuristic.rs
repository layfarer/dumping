use std::{
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

use crate::graph::{Graph, NodeId, reconstruct_path};

use super::{ShortestPaths, dijkstra::Entry};

#[must_use]
pub fn euclidean_dist((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> f64 {
    (x1 - x2).hypot(y1 - y2)
}

/// Greedy best-first search: always expands the node with the smallest `h`.
/// Path found not necessarily the shortest.
/// Return the predecessor array.
///
/// # Panics
/// Panic if `h` does not have one entry per node.
#[must_use]
pub fn greedy_search<G: Graph>(
    graph: &G,
    h: &[f64],
    start: NodeId,
    goal: NodeId,
) -> Vec<Option<NodeId>> {
    let n = graph.num_nodes();
    assert_eq!(h.len(), n, "need one heuristic value per node");

    let mut last = vec![None; n];
    let mut seen = vec![false; n];
    let mut heap = BinaryHeap::new();
    if start < n {
        seen[start] = true;
        heap.push(Entry {
            cost: h[start],
            node: start,
        });
    }

    while let Some(Entry { node, .. }) = heap.pop() {
        if node == goal {
            break;
        }
        for (next, _) in graph.neighbors(node) {
            if !std::mem::replace(&mut seen[next], true) {
                last[next] = Some(node);
                heap.push(Entry {
                    cost: h[next],
                    node: next,
                });
            }
        }
    }
    last
}

/// A*: expand the node with the smallest `cost so far + h`.
/// The path to `goal` is shortest if `h` never overestimates.
/// Entry for nodes other than `goal` may not be final.
///
/// # Panics
/// Panic if `h` has the wrong length or an edge weight is negative or NaN.
#[must_use]
pub fn astar_search<G>(graph: &G, h: &[f64], start: NodeId, goal: NodeId) -> ShortestPaths
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    assert_eq!(h.len(), n, "need one heuristic value per node");

    let mut dist = vec![None; n];
    let mut last = vec![None; n];
    let mut heap = BinaryHeap::new();
    if start < n {
        dist[start] = Some(0.0);
        heap.push(Entry {
            cost: h[start],
            node: start,
        });
    }

    while let Some(Entry { cost, node }) = heap.pop() {
        let Some(so_far) = dist[node] else { continue };
        if cost > so_far + h[node] {
            continue;
        }
        if node == goal {
            break;
        }

        for (next, &weight) in graph.neighbors(node) {
            let weight: f64 = weight.into();
            assert!(weight >= 0.0, "A* needs non-negative weights");

            let candidate = so_far + weight;
            if dist[next].is_none_or(|best| candidate < best) {
                dist[next] = Some(candidate);
                last[next] = Some(node);
                heap.push(Entry {
                    cost: candidate + h[next],
                    node: next,
                });
            }
        }
    }

    ShortestPaths { dist, last }
}

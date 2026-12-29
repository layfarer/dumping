use std::{error::Error, fmt};

use crate::graph::{Graph, NodeId};

use super::ShortestPaths;

/// A negative cycle is reachable from the start, so shortest paths are undefined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeCycle;

impl fmt::Display for NegativeCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("negative cycle reachable from the start node")
    }
}

impl Error for NegativeCycle {}

/// Bellman-Ford, O(V * E) on adjacency lists. Allows negative weights.
/// Every entry is `None` if `start` is out of range.
///
/// # Errors
/// Returns [`NegativeCycle`] if one is reachable from `start`.
pub fn bellman_ford<G>(graph: &G, start: NodeId) -> Result<ShortestPaths, NegativeCycle>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    let mut dist: Vec<Option<f64>> = vec![None; n];
    let mut last = vec![None; n];

    if start >= n {
        return Ok(ShortestPaths { dist, last });
    }
    dist[start] = Some(0.0);

    // A shortest path has at most n - 1 edges, so a change in round n
    // proves that a negative cycle exists
    for _ in 0..n {
        let mut changed = false;

        // `neighbors` covers both directions of an undirected edge,
        // while `edges` would yield it only once
        for from in 0..n {
            let Some(base) = dist[from] else { continue };

            for (to, &weight) in graph.neighbors(from) {
                let candidate = base + weight.into();
                if dist[to].is_none_or(|best| candidate < best) {
                    dist[to] = Some(candidate);
                    last[to] = Some(from);
                    changed = true;
                }
            }
        }

        // Stop early once a whole round changes nothing
        if !changed {
            return Ok(ShortestPaths { dist, last });
        }
    }

    Err(NegativeCycle)
}

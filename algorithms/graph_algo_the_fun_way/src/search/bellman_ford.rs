use super::ShortestPaths;
use crate::graph::{Graph, NodeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeCycle;

impl std::fmt::Display for NegativeCycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("negative cycle reachable from the start node")
    }
}

impl std::error::Error for NegativeCycle {}

/// Allow negative weights.
/// Every entry is `None` if `start` is out of range.
/// Complexity: O(VE) time and O(V) auxiliary space for adjacency-list graphs.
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

    for _ in 0..n {
        let mut changed = false;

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

        if !changed {
            return Ok(ShortestPaths { dist, last });
        }
    }

    Err(NegativeCycle)
}

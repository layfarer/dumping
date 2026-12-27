use crate::graph::{Graph, NodeId, reconstruct_path};

use super::NegativeCycle;

const INF: f64 = f64::INFINITY;

#[derive(Debug, Clone, PartialEq)]
pub struct AllPairs {
    num_nodes: usize,
    dist: Vec<f64>,            // `INF` means unreachable.
    last: Vec<Option<NodeId>>, // predecessor of `to` on the path from `from`
}

impl AllPairs {
    #[must_use]
    pub fn dist(&self, from: NodeId, to: NodeId) -> Option<f64> {
        let n = self.num_nodes;
        if from >= n || to >= n {
            return None;
        }
        Some(self.dist[from * n + to]).filter(|d| d.is_finite())
    }

    /// Nodes on a shortest path. Both ends included.
    #[must_use]
    pub fn path(&self, from: NodeId, to: NodeId) -> Option<Vec<NodeId>> {
        self.dist(from, to)?;
        let n = self.num_nodes;
        reconstruct_path(&self.last[from * n..][..n], to)
    }
}

/// Compute shortest paths between every pair and detect negative cycles.
/// Complexity: O(V^3) time and O(V^2) space.
pub fn floyd_warshall<G>(graph: &G) -> Result<AllPairs, NegativeCycle>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    let len = n.checked_mul(n).expect("distance matrix too large");
    let mut dist = vec![INF; len];
    let mut last = vec![None; len];

    for from in 0..n {
        dist[from * n + from] = 0.0;
        for (to, &weight) in graph.neighbors(from) {
            let weight: f64 = weight.into();
            if weight < dist[from * n + to] {
                dist[from * n + to] = weight;
                if from != to {
                    last[from * n + to] = Some(from);
                }
            }
        }
    }

    for k in 0..n {
        // A negative diagonal means a node can reach itself at negative cost.
        // Check before each round so values cannot blow up.
        if (0..n).any(|i| dist[i * n + i] < 0.0) {
            return Err(NegativeCycle);
        }

        for i in 0..n {
            let to_k = dist[i * n + k];
            if to_k == INF {
                continue;
            }
            for j in 0..n {
                let candidate = to_k + dist[k * n + j];
                if candidate < dist[i * n + j] {
                    dist[i * n + j] = candidate;
                    last[i * n + j] = last[k * n + j];
                }
            }
        }
    }

    if (0..n).any(|i| dist[i * n + i] < 0.0) {
        return Err(NegativeCycle);
    }
    Ok(AllPairs {
        num_nodes: n,
        dist,
        last,
    })
}

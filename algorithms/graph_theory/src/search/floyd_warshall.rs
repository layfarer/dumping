use crate::graph::{Graph, INF, NodeId, reconstruct_path};

use super::NegativeCycle;

/// All-pairs shortest paths, stored row-major.
#[derive(Debug, Clone, PartialEq)]
pub struct AllPairs {
    num_nodes: usize,
    dist: Vec<f64>,            // `INF` means unreachable
    last: Vec<Option<NodeId>>, // predecessor of `to` on the path from `from`
}

impl AllPairs {
    /// Cost from `from` to `to`, `None` if unreachable or out of range.
    #[must_use]
    pub fn dist(&self, from: NodeId, to: NodeId) -> Option<f64> {
        let n = self.num_nodes;
        if from >= n || to >= n {
            return None;
        }
        Some(self.dist[from * n + to]).filter(|d| d.is_finite())
    }

    /// Nodes on a shortest path, both ends included.
    #[must_use]
    pub fn path(&self, from: NodeId, to: NodeId) -> Option<Vec<NodeId>> {
        self.dist(from, to)?;
        let n = self.num_nodes;
        // Each row is an ordinary predecessor array rooted at `from`
        reconstruct_path(&self.last[from * n..][..n], to)
    }
}

/// Floyd-Warshall, O(V^3) time and O(V^2) memory. Allows negative weights.
///
/// # Errors
/// Returns [`NegativeCycle`] if the graph has one.
///
/// # Panics
/// Panics if `V * V` overflows `usize`.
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
            // A positive self-loop never beats the empty path
            if weight < dist[from * n + to] {
                dist[from * n + to] = weight;
                if from != to {
                    last[from * n + to] = Some(from);
                }
            }
        }
    }

    // After round `k`, paths may pass through nodes `0..=k`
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

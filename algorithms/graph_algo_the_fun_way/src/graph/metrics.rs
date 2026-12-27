use crate::search::{NegativeCycle, floyd_warshall};

use super::{Graph, NodeId};

/// Neighbors are outgoing ones, and self-loops are ignored.
/// Return `None` if `node` is out of range, and `Some(0.0)` if it has
/// fewer than two neighbors.
/// Complexity: O(k^2) edge lookups, where k is the node's neighbor count.
#[must_use]
pub fn clustering_coefficient<G: Graph>(graph: &G, node: NodeId) -> Option<f64> {
    if node >= graph.num_nodes() {
        return None;
    }

    let neighbors: Vec<NodeId> = graph
        .neighbors(node)
        .map(|(v, _)| v)
        .filter(|&v| v != node)
        .collect();

    let k = neighbors.len();
    if k < 2 {
        return Some(0.0);
    }

    let links: usize = neighbors
        .iter()
        .map(|&u| {
            neighbors
                .iter()
                .filter(|&&w| u != w && graph.contains_edge(u, w))
                .count()
        })
        .sum();

    Some(links as f64 / (k * (k - 1)) as f64)
}

/// Mean of the local coefficient over all nodes, or `None` for an empty graph.
/// Complexity: O(sum(k_v^2)) edge lookups over all nodes.
#[must_use]
pub fn average_clustering_coefficient<G: Graph>(graph: &G) -> Option<f64> {
    let n = graph.num_nodes();
    if n == 0 {
        return None;
    }

    let sum: f64 = (0..n)
        .filter_map(|node| clustering_coefficient(graph, node))
        .sum();

    Some(sum / n as f64)
}

/// The largest shortest path cost over all ordered pairs of nodes.
/// Return `Ok(None)` if the graph is empty or some nodes cannot reach another.
/// Complexity: O(V^3) time and O(V^2) space.
pub fn diameter<G>(graph: &G) -> Result<Option<f64>, NegativeCycle>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let all = floyd_warshall(graph)?;
    let n = graph.num_nodes();

    let mut longest: Option<f64> = None;
    for from in 0..n {
        for to in 0..n {
            let Some(cost) = all.dist(from, to) else {
                return Ok(None);
            };
            longest = Some(longest.map_or(cost, |best| best.max(cost)));
        }
    }
    Ok(longest)
}

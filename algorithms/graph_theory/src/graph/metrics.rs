use super::{Graph, NodeId};

/// Local clustering coefficient: the fraction of ordered neighbor pairs
/// `(u, w)` of `node` that are connected by an edge `u -> w`.
///
/// Neighbors are outgoing ones, and self-loops are ignored.
/// Returns `None` if `node` is out of range, and `Some(0.0)` if it has
/// fewer than two neighbors.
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

    // Ordered pairs: an undirected edge is counted twice, which gives
    // the usual 2L / (k * (k - 1)) formula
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

/// Mean of the local coefficients over all nodes, or `None` for an empty graph.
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

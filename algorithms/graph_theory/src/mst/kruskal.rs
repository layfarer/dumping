use crate::graph::{Edge, Undirected};

use super::UnionFind;

/// Kruskal, O(E log E). Returns `None` if the graph is disconnected.
#[must_use]
pub fn kruskal<G>(graph: &G) -> Option<Vec<Edge<G::Weight>>>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let mut edges: Vec<_> = graph
        .edges()
        .map(|e| Edge::new(e.from(), e.to(), *e.weight))
        .collect();
    edges.sort_by(|a, b| a.weight.into().total_cmp(&b.weight.into()));

    let mut sets = UnionFind::new(graph.num_nodes());
    // Keep an edge only if it joins two different components
    edges.retain(|e| sets.union(e.from(), e.to()));

    (sets.num_sets() <= 1).then_some(edges)
}

use rand::{Rng, seq::SliceRandom};

use crate::{
    graph::{Edge, Undirected},
    search::euclidean_dist,
};

use super::UnionFind;

/// Maze generation: Kruskal with a random edge order. The returned edges are
/// the open passages. A disconnected graph yields a spanning forest.
/// Complexity: O(E log E) time and O(V + E) space.
#[must_use]
pub fn randomized_kruskal<G: Undirected>(graph: &G, rng: &mut impl Rng) -> Vec<Edge<()>> {
    let mut edges: Vec<_> = graph
        .edges()
        .map(|e| Edge::new(e.from(), e.to(), ()))
        .collect();
    edges.shuffle(rng);

    let mut sets = UnionFind::new(graph.num_nodes());
    edges.retain(|e| sets.union(e.from(), e.to()));
    edges
}

/// Single-linkage hierarchical clustering, O(n^2 log n).
/// Return the merge links in order of increasing distance.
/// Complexity: O(n^2 log n) time and O(n^2) space.
#[must_use]
pub fn single_linkage_clustering(points: &[(f64, f64)]) -> Vec<Edge<f64>> {
    let mut links: Vec<Edge<f64>> = (0..points.len())
        .flat_map(|a| {
            (a + 1..points.len())
                .map(move |b| Edge::new(a, b, euclidean_dist(points[a], points[b])))
        })
        .collect();
    links.sort_by(|a, b| a.weight.total_cmp(&b.weight));

    let mut sets = UnionFind::new(points.len());
    links.retain(|l| sets.union(l.from(), l.to()));
    links
}

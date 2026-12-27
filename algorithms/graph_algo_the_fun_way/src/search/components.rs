use crate::graph::Undirected;

use super::dfs::traverse;

/// Return the component ID of every node. IDs start at 0 and are assigned
/// in order of the smallest node index in each component.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
#[must_use]
pub fn connected_components<G: Undirected>(graph: &G) -> Vec<usize> {
    let n = graph.num_nodes();
    let mut seen = vec![false; n];
    let mut component = vec![0; n];
    let mut next_id = 0;

    for root in 0..n {
        if !seen[root] {
            component[root] = next_id;
            traverse(graph, root, &mut seen, &mut |_| {}, &mut |_, to| {
                component[to] = next_id
            });
            next_id += 1;
        }
    }
    component
}

use super::{Graph, NodeId};

#[must_use]
/// Complexity: O(L) edge lookups, where L is the path length.
pub fn valid_path<G: Graph>(graph: &G, path: &[NodeId]) -> bool {
    match path {
        [] => true,
        [node] => *node < graph.num_nodes(),
        _ => path.windows(2).all(|w| graph.contains_edge(w[0], w[1])),
    }
}

#[must_use]
/// Complexity: O(L) edge lookups, where L is the number of edges.
pub fn valid_edge_path<G: Graph>(graph: &G, path: &[(NodeId, NodeId)]) -> bool {
    path.iter().all(|&(from, to)| graph.contains_edge(from, to))
        && path.windows(2).all(|w| w[0].1 == w[1].0)
}

/// valid last array:
///     - one entry per node
///     - last[v] = Some(u) -> graph has (u, v) edge
///     - no cycle from last
/// Complexity: O(V^2) predecessor steps plus V edge lookups.
#[must_use]
pub fn valid_last_path<G: Graph>(graph: &G, last: &[Option<NodeId>]) -> bool {
    if last.len() != graph.num_nodes() {
        return false;
    }

    let links_exist = last
        .iter()
        .enumerate()
        .all(|(v, &prev)| prev.is_none_or(|u| graph.contains_edge(u, v)));

    links_exist && (0..last.len()).all(|v| reconstruct_path(last, v).is_some())
}

#[must_use]
/// Complexity: O(L) time and O(L) space, where L is the reconstructed path length.
pub fn reconstruct_path(last: &[Option<NodeId>], end: NodeId) -> Option<Vec<NodeId>> {
    let mut path = Vec::new();
    let mut cur = Some(end);

    while let Some(node) = cur {
        if path.len() == last.len() {
            return None;
        }
        path.push(node);
        cur = *last.get(node)?;
    }

    path.reverse();
    Some(path)
}

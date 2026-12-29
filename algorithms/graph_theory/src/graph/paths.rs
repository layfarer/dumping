use super::{Graph, NodeId};

/// Rebuilds the path ending at `end` by following predecessor links.
/// Returns `None` if an index is out of range or the links form a cycle.
#[must_use]
pub fn reconstruct_path(last: &[Option<NodeId>], end: NodeId) -> Option<Vec<NodeId>> {
    let mut path = Vec::new();
    let mut current = Some(end);

    while let Some(node) = current {
        if path.len() == last.len() {
            return None;
        }
        path.push(node);
        current = *last.get(node)?;
    }

    path.reverse();
    Some(path)
}

/// Checks that every node exists and consecutive nodes are connected.
#[must_use]
pub fn is_valid_path<G: Graph>(graph: &G, path: &[NodeId]) -> bool {
    match path {
        [] => true,
        [node] => *node < graph.num_nodes(),
        _ => path.windows(2).all(|w| graph.contains_edge(w[0], w[1])),
    }
}

/// Checks that every edge exists and each one starts where the previous ends.
#[must_use]
pub fn is_valid_edge_path<G: Graph>(graph: &G, path: &[(NodeId, NodeId)]) -> bool {
    path.iter().all(|&(from, to)| graph.contains_edge(from, to))
        && path.windows(2).all(|w| w[0].1 == w[1].0)
}

/// Checks that `last` is a valid predecessor array for `graph`.
#[must_use]
pub fn is_valid_last_path<G: Graph>(graph: &G, last: &[Option<NodeId>]) -> bool {
    last.len() == graph.num_nodes()
        && last
            .iter()
            .enumerate()
            .all(|(v, &prev)| prev.is_none_or(|u| graph.contains_edge(u, v)))
        && (0..last.len()).all(|v| reconstruct_path(last, v).is_some())
}

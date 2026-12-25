use std::iter::Sum;

use super::{Graph, NodeId};

#[must_use]
pub fn valid_node_path<G: Graph>(graph: &G, path: &[NodeId]) -> bool {
    match path {
        [] => true,
        [node] => *node < graph.num_nodes(),
        _ => path.windows(2).all(|w| graph.contains_edge(w[0], w[1])),
    }
}

#[must_use]
pub fn valid_edge_path<G: Graph>(graph: &G, path: &[(NodeId, NodeId)]) -> bool {
    path.iter().all(|&(from, to)| graph.contains_edge(from, to))
        && path.windows(2).all(|w| w[0].1 == w[1].0)
}

/// valid last array:
///     - one entry per node
///     - last[v] = Some(u) -> graph has (u, v) edge
///     - no cycle from last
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

/// Total weight of a walk given as `(from, to)` steps.
/// Return `None` if the steps are not connected or an edge is missing.
/// An empty path costs 0.
#[must_use]
pub fn edge_path_cost<G>(graph: &G, path: &[(NodeId, NodeId)]) -> Option<G::Weight>
where
    G: Graph,
    G::Weight: for<'a> Sum<&'a G::Weight>,
{
    if !path.windows(2).all(|w| w[0].1 == w[1].0) {
        return None;
    }

    // Summing `Option`s yields `None` as soon as one edge is missing
    path.iter().map(|&(from, to)| graph.weight(from, to)).sum()
}

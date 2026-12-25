use crate::graph::{Graph, NodeId};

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

#[must_use]
pub fn reconstruct_path(last: &[Option<NodeId>], end: NodeId) -> Option<Vec<NodeId>> {
    let mut path = Vec::new();
    let mut cur = Some(end);

    while let Some(node) = cur {
        path.push(node);
        cur = *last.get(node)?;
    }

    path.reverse();
    Some(path)
}

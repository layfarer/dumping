use std::collections::BinaryHeap;

use crate::{
    graph::{Edge, NodeId, Undirected},
    search::Entry,
};

/// Prim with a lazy binary heap, O((V + E) log V).
/// Return `None` if the graph is disconnected.
#[must_use]
pub fn prim<G>(graph: &G) -> Option<Vec<Edge<G::Weight>>>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    let mut in_tree = vec![false; n];
    let mut best: Vec<Option<(NodeId, G::Weight)>> = vec![None; n];
    let mut heap = BinaryHeap::new();
    let mut tree = Vec::with_capacity(n.saturating_sub(1));

    if n > 0 {
        heap.push(Entry { cost: 0.0, node: 0 });
    }

    while let Some(Entry { node, .. }) = heap.pop() {
        if std::mem::replace(&mut in_tree[node], true) {
            continue;
        }
        if let Some((parent, weight)) = best[node] {
            tree.push(Edge::new(parent, node, weight));
        }

        for (next, &weight) in graph.neighbors(node) {
            let cost: f64 = weight.into();
            if !in_tree[next] && best[next].is_none_or(|(_, w)| cost < w.into()) {
                best[next] = Some((node, weight));
                heap.push(Entry { cost, node: next });
            }
        }
    }

    in_tree.iter().all(|&joined| joined).then_some(tree)
}


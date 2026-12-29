//! Hierholzer's algorithm, O(V + E log V) with sorted adjacency sets.

use std::collections::BTreeSet;

use crate::graph::{Directed, Graph, NodeId, Undirected};

fn adjacency<G: Graph>(graph: &G) -> Vec<BTreeSet<NodeId>> {
    (0..graph.num_nodes())
        .map(|v| graph.neighbors(v).map(|(u, _)| u).collect())
        .collect()
}

/// Walks unused edges until stuck, and records nodes while backing out.
/// Returns `None` if the edges are not all connected.
fn hierholzer(
    mut unused: Vec<BTreeSet<NodeId>>,
    start: NodeId,
    edges: usize,
    undirected: bool,
) -> Option<Vec<NodeId>> {
    let mut stack = vec![start];
    let mut path = Vec::with_capacity(edges + 1);

    while let Some(&node) = stack.last() {
        if let Some(next) = unused[node].pop_first() {
            if undirected {
                unused[next].remove(&node);
            }
            stack.push(next);
        } else {
            path.push(node);
            stack.pop();
        }
    }

    path.reverse();
    (path.len() == edges + 1).then_some(path)
}

/// A walk using every edge exactly once. It is a cycle when the first and last
/// nodes are equal. A graph without edges gives an empty walk.
#[must_use]
pub fn eulerian_path_directed<G: Directed>(graph: &G) -> Option<Vec<NodeId>> {
    let unused = adjacency(graph);
    let mut incoming = vec![0; unused.len()];
    for &to in unused.iter().flatten() {
        incoming[to] += 1;
    }
    let edges = unused.iter().map(BTreeSet::len).sum();
    if edges == 0 {
        return Some(Vec::new());
    }

    // Balanced everywhere, except possibly one start (+1) and one end (-1)
    let mut starts = Vec::new();
    let mut ends = 0;
    for (node, out) in unused.iter().enumerate() {
        match out.len().checked_signed_diff(incoming[node])? {
            0 => {}
            1 => starts.push(node),
            -1 => ends += 1,
            _ => return None,
        }
    }
    if starts.len() > 1 || ends != starts.len() {
        return None;
    }

    let start = starts
        .first()
        .copied()
        .or_else(|| unused.iter().position(|out| !out.is_empty()))?;
    hierholzer(unused, start, edges, false)
}

/// Undirected version: zero or two nodes may have an odd degree.
#[must_use]
pub fn eulerian_path_undirected<G: Undirected>(graph: &G) -> Option<Vec<NodeId>> {
    let unused = adjacency(graph);
    let edges = graph.edges().count();
    if edges == 0 {
        return Some(Vec::new());
    }

    // A self-loop adds 2 to the degree but appears once in the set
    let odd: Vec<NodeId> = (0..unused.len())
        .filter(|&v| !(unused[v].len() + usize::from(unused[v].contains(&v))).is_multiple_of(2))
        .collect();
    if !matches!(odd.len(), 0 | 2) {
        return None;
    }

    let start = odd
        .first()
        .copied()
        .or_else(|| unused.iter().position(|set| !set.is_empty()))?;
    hierholzer(unused, start, edges, true)
}

use crate::graph::{Graph, NodeId};

/// Mark every node reachable from `start`.
#[must_use]
pub fn dfs<G: Graph>(graph: &G, start: NodeId) -> Vec<bool> {
    let mut seen = vec![false; graph.num_nodes()];
    if start < seen.len() {
        visit(graph, start, &mut seen, &mut |_, _| {});
    }
    seen
}

/// Run DFS from every unvisited mode and return the roots of the DFS forest.
/// For an undirected graph, there is one root per connected component.
#[must_use]
pub fn dfs_all<G: Graph>(graph: &G) -> Vec<NodeId> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut roots = Vec::new();

    for node in 0..graph.num_nodes() {
        if !seen[node] {
            roots.push(node);
            visit(graph, node, &mut seen, &mut |_, _| {});
        }
    }
    roots
}

/// Return the predecessor array of the DFS forest. Roots have `None`.
#[must_use]
pub fn dfs_path<G: Graph>(graph: &G) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];

    for node in 0..graph.num_nodes() {
        if !seen[node] {
            visit(graph, node, &mut seen, &mut |from, to| {
                last[to] = Some(from)
            });
        }
    }
    last
}

/// Recursive DFS. `on_tree_edge(from, to)` runs when `to` is first discovered.
pub(super) fn visit<G: Graph>(
    graph: &G,
    node: NodeId,
    seen: &mut [bool],
    on_tree_edge: &mut impl FnMut(NodeId, NodeId),
) {
    seen[node] = true;

    for (neighbor, _) in graph.neighbors(node) {
        if !seen[neighbor] {
            on_tree_edge(node, neighbor);
            visit(graph, node, seen, on_tree_edge);
        }
    }
}

/// Iteraive DFS from `start`, visiting neighbors in the order of `neighbors()` (ascending index).
#[must_use]
pub fn dfs_stack<G: Graph>(graph: &G, start: NodeId) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];
    if start >= graph.num_nodes() {
        return last;
    }

    let mut stack = vec![start];
    while let Some(node) = stack.pop() {
        if std::mem::replace(&mut seen[node], true) {
            continue;
        }

        let mark = stack.len();
        for (neighbor, _) in graph.neighbors(node) {
            if !seen[neighbor] {
                last[neighbor] = Some(node);
                stack.push(neighbor);
            }
        }
        stack[mark..].reverse();
    }
    last
}

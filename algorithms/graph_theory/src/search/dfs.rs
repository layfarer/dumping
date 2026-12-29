use crate::graph::{Graph, NodeId};

/// Returns the nodes reachable from `start` in DFS visit order.
/// Empty if `start` is out of range.
#[must_use]
pub fn dfs<G: Graph>(graph: &G, start: NodeId) -> Vec<NodeId> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut order = Vec::new();
    if start < seen.len() {
        traverse(
            graph,
            start,
            &mut seen,
            &mut |node| order.push(node),
            &mut |_, _| {},
        );
    }
    order
}

/// Returns the predecessor array of the DFS forest over the whole graph.
/// Roots have `None`.
#[must_use]
pub fn dfs_all<G: Graph>(graph: &G) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];

    for node in 0..graph.num_nodes() {
        if !seen[node] {
            traverse(graph, node, &mut seen, &mut |_| {}, &mut |from, to| {
                last[to] = Some(from)
            });
        }
    }
    last
}

/// Returns the predecessor array of the DFS tree rooted at `start`.
/// Every entry is `None` if `start` is out of range.
#[must_use]
pub fn dfs_path<G: Graph>(graph: &G, start: NodeId) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];
    if start < seen.len() {
        traverse(graph, start, &mut seen, &mut |_| {}, &mut |from, to| {
            last[to] = Some(from)
        });
    }
    last
}

/// Recursive DFS, `start` must be in range and unvisited.
/// `on_visit` runs when a node is visited and `on_tree_edge(from, to)`
/// runs when `to` is first discovered.
pub(super) fn traverse<G: Graph>(
    graph: &G,
    start: NodeId,
    seen: &mut [bool],
    on_visit: &mut impl FnMut(NodeId),
    on_tree_edge: &mut impl FnMut(NodeId, NodeId),
) {
    seen[start] = true;
    on_visit(start);

    for (neighbor, _) in graph.neighbors(start) {
        if !seen[neighbor] {
            on_tree_edge(start, neighbor);
            traverse(graph, neighbor, seen, on_visit, on_tree_edge);
        }
    }
}

/// Iterative DFS from `start`, visiting neighbors in the order of `neighbors()`
/// (ascending index). Returns the predecessor array.
/// Every entry is `None` if `start` is out of range.
#[must_use]
pub fn dfs_stack<G: Graph>(graph: &G, start: NodeId) -> Vec<Option<NodeId>> {
    let mut seen = vec![false; graph.num_nodes()];
    let mut last = vec![None; graph.num_nodes()];
    if start >= graph.num_nodes() {
        return last;
    }

    let mut stack = vec![start];
    while let Some(node) = stack.pop() {
        // A node may be pushed several times before it is visited
        if std::mem::replace(&mut seen[node], true) {
            continue;
        }

        let mark = stack.len();
        for (neighbor, _) in graph.neighbors(node) {
            if !seen[neighbor] {
                // Overwriting is intended: the latest push is popped first
                last[neighbor] = Some(node);
                stack.push(neighbor);
            }
        }
        // Reverse only the new entries so the smallest index ends up on top
        stack[mark..].reverse();
    }
    last
}

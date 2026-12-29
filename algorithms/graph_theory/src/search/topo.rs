use crate::graph::{Directed, DirectedGraph, Graph, NodeId};

/// Checks that `ordering` lists every node once and all edges point forward.
#[must_use]
pub fn is_topo_ordered<G: Directed>(graph: &G, ordering: &[NodeId]) -> bool {
    let n = graph.num_nodes();
    if ordering.len() != n {
        return false;
    }

    let mut position = vec![None; n];
    for (pos, &node) in ordering.iter().enumerate() {
        match position.get_mut(node) {
            Some(slot @ None) => *slot = Some(pos),
            _ => return false, // out of range or repeated
        }
    }

    // Every node has a position now, so comparing the `Option`s is safe
    (0..n).all(|from| {
        graph
            .neighbors(from)
            .all(|(to, _)| position[from] < position[to])
    })
}

/// Kahn's algorithm, O(V + E). Returns `None` if the graph has a cycle.
#[must_use]
pub fn kahn<G: Directed>(graph: &G) -> Option<Vec<NodeId>> {
    let n = graph.num_nodes();
    let mut in_degree = vec![0_usize; n];
    for from in 0..n {
        for (to, _) in graph.neighbors(from) {
            in_degree[to] += 1;
        }
    }

    // Nodes whose prerequisites are all placed
    let mut ready: Vec<NodeId> = (0..n).filter(|&v| in_degree[v] == 0).collect();
    let mut order = Vec::with_capacity(n);

    while let Some(node) = ready.pop() {
        order.push(node);
        for (next, _) in graph.neighbors(node) {
            in_degree[next] -= 1;
            if in_degree[next] == 0 {
                ready.push(next);
            }
        }
    }

    // Nodes on a cycle never reach in-degree 0
    (order.len() == n).then_some(order)
}

/// DFS version: reverse of the post-order. Returns `None` if there is a cycle.
#[must_use]
pub fn topological_dfs<G: Directed>(graph: &G) -> Option<Vec<NodeId>> {
    let n = graph.num_nodes();
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);

    for node in 0..n {
        if !seen[node] {
            post_order(graph, node, &mut seen, &mut order);
        }
    }
    order.reverse();

    // DFS alone does not notice cycles, so verify the result
    is_topo_ordered(graph, &order).then_some(order)
}

pub(super) fn post_order<G: Graph>(
    graph: &G,
    node: NodeId,
    seen: &mut [bool],
    order: &mut Vec<NodeId>,
) {
    seen[node] = true;
    for (next, _) in graph.neighbors(node) {
        if !seen[next] {
            post_order(graph, next, seen, order);
        }
    }
    // Appended only after all descendants
    order.push(node);
}

#[must_use]
pub fn has_cycle<G: Directed>(graph: &G) -> bool {
    kahn(graph).is_none()
}

/// Orders items so that every pointer goes forward. `options[i]` holds the
/// targets of item `i`. Returns `None` if the pointers form a cycle.
///
/// # Panics
/// Panics if a target is not a valid item index.
#[must_use]
pub fn sort_forward_pointers(options: &[Vec<Option<NodeId>>]) -> Option<Vec<NodeId>> {
    let mut graph = DirectedGraph::<()>::new(options.len());
    for (from, targets) in options.iter().enumerate() {
        for &to in targets.iter().flatten() {
            graph
                .insert_edge(from, to, ())
                .expect("target must be a valid item index");
        }
    }
    kahn(&graph)
}

use crate::graph::{Directed, DirectedGraph, Graph, NodeId};

/// Check that `ordering` lists every node oncve and all edges point forward.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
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

    (0..n).all(|from| {
        graph
            .neighbors(from)
            .all(|(to, _)| position[from] < position[to])
    })
}

/// Return `None` if the graph has a cycle.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
#[must_use]
pub fn kahn<G: Directed>(graph: &G) -> Option<Vec<NodeId>> {
    let n = graph.num_nodes();
    let mut in_degree = vec![0; n];
    for from in 0..n {
        for (to, _) in graph.neighbors(from) {
            in_degree[to] += 1;
        }
    }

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

    (order.len() == n).then_some(order)
}

/// DFS version: reverse of the post-order. Return `None` if there is a cycle.
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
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
    is_topo_ordered(graph, &order).then_some(order)
}

fn post_order<G: Graph>(graph: &G, node: NodeId, seen: &mut [bool], order: &mut Vec<NodeId>) {
    seen[node] = true;
    for (next, _) in graph.neighbors(node) {
        if !seen[next] {
            post_order(graph, next, seen, order);
        }
    }
    order.push(node);
}

#[must_use]
/// Complexity: O(V + E) time and O(V) auxiliary space for adjacency-list graphs.
pub fn has_cycle<G: Directed>(graph: &G) -> bool {
    kahn(graph).is_none()
}

/// Order items so that every pointer goes forward. `options[i]` holds the
/// targets of item `i`. Return `None` if the pointers form a cycle.
///
/// # Panics
/// Panic if a target is not a valid item index.
/// Complexity: O(V + E) time and O(V + E) space.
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

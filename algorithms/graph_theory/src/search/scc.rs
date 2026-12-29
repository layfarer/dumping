use crate::graph::{Directed, DirectedGraph, Graph, NodeId};

use super::{bfs, topo::post_order};

/// Checks that every node in `nodes` can reach all the others.
/// This does not check that the set is maximal.
#[must_use]
pub fn is_strongly_connected<G: Directed>(graph: &G, nodes: &[NodeId]) -> bool {
    nodes.iter().all(|&from| {
        let mut reachable = vec![false; graph.num_nodes()];
        for node in bfs(graph, from) {
            reachable[node] = true;
        }
        nodes.iter().all(|&to| reachable.get(to) == Some(&true))
    })
}

/// Returns a copy of the graph with every edge reversed.
#[must_use]
pub fn transpose<G>(graph: &G) -> DirectedGraph<G::Weight>
where
    G: Directed,
    G::Weight: Clone,
{
    let mut reversed = DirectedGraph::new(graph.num_nodes());
    for edge in graph.edges() {
        reversed
            .insert_edge(edge.to(), edge.from(), (*edge.weight).clone())
            .expect("same node set");
    }
    reversed
}

/// Kosaraju-Sharir, O(V + E). Components come out in topological order.
#[must_use]
pub fn kosaraju<G>(graph: &G) -> Vec<Vec<NodeId>>
where
    G: Directed,
    G::Weight: Clone,
{
    let n = graph.num_nodes();

    // Pass 1: record the finish order
    let mut seen = vec![false; n];
    let mut finished = Vec::with_capacity(n);
    for node in 0..n {
        if !seen[node] {
            post_order(graph, node, &mut seen, &mut finished);
        }
    }

    // Pass 2: search the transpose, latest finish first
    let reversed = transpose(graph);
    let mut seen = vec![false; n];
    let mut components = Vec::new();
    for &start in finished.iter().rev() {
        if !seen[start] {
            let mut component = Vec::new();
            post_order(&reversed, start, &mut seen, &mut component);
            components.push(component);
        }
    }
    components
}

/// Tarjan, O(V + E) with a single DFS. Components come out in reverse
/// topological order.
#[must_use]
pub fn tarjan<G: Directed>(graph: &G) -> Vec<Vec<NodeId>> {
    let n = graph.num_nodes();
    let mut state = Tarjan {
        disc: vec![None; n],
        low: vec![0; n],
        on_stack: vec![false; n],
        stack: Vec::new(),
        time: 0,
        components: Vec::new(),
    };

    for node in 0..n {
        if state.disc[node].is_none() {
            state.visit(graph, node);
        }
    }
    state.components
}

struct Tarjan {
    disc: Vec<Option<usize>>,
    low: Vec<usize>,
    on_stack: Vec<bool>,
    stack: Vec<NodeId>, // visited nodes not yet assigned to a component
    time: usize,
    components: Vec<Vec<NodeId>>,
}

impl Tarjan {
    fn visit<G: Graph>(&mut self, graph: &G, node: NodeId) {
        let order = self.time;
        self.time += 1;
        self.disc[node] = Some(order);
        self.low[node] = order;
        self.on_stack[node] = true;
        let mark = self.stack.len();
        self.stack.push(node);

        for (next, _) in graph.neighbors(node) {
            match self.disc[next] {
                None => {
                    self.visit(graph, next);
                    self.low[node] = self.low[node].min(self.low[next]);
                }
                Some(seen_at) if self.on_stack[next] => {
                    self.low[node] = self.low[node].min(seen_at);
                }
                // The component of `next` is already closed
                Some(_) => {}
            }
        }

        // `node` is the root of a component: everything above it belongs to it
        if self.low[node] == order {
            let component = self.stack.split_off(mark);
            for &member in &component {
                self.on_stack[member] = false;
            }
            self.components.push(component);
        }
    }
}

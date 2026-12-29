//! Matching on bipartite graphs.

use std::collections::VecDeque;

use crate::{
    flow::dinic,
    graph::{DirectedGraph, Graph, NodeId, Undirected, reconstruct_path},
    search::bellman_ford,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Matching {
    pub partner: Vec<Option<NodeId>>,
    /// Total weight of the matched edges.
    pub score: f64,
}

impl Matching {
    fn empty(num_nodes: usize) -> Self {
        Self {
            partner: vec![None; num_nodes],
            score: 0.0,
        }
    }

    fn add_edge(&mut self, a: NodeId, b: NodeId, score: f64) {
        self.partner[a] = Some(b);
        self.partner[b] = Some(a);
        self.score += score;
    }

    fn remove_edge(&mut self, a: NodeId, b: NodeId, score: f64) {
        self.partner[a] = None;
        self.partner[b] = None;
        self.score -= score;
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.partner.iter().flatten().count() / 2
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Two-colors the graph with BFS, `true` marks the left side.
/// Returns `None` if the graph is not bipartite (it has an odd cycle).
#[must_use]
pub fn bipartite_labeling<G: Undirected>(graph: &G) -> Option<Vec<bool>> {
    let mut label: Vec<Option<bool>> = vec![None; graph.num_nodes()];

    for start in 0..graph.num_nodes() {
        if label[start].is_some() {
            continue;
        }
        label[start] = Some(true);
        let mut pending = VecDeque::from([(start, true)]);

        while let Some((node, side)) = pending.pop_front() {
            for (next, _) in graph.neighbors(node) {
                match label[next] {
                    None => {
                        label[next] = Some(!side);
                        pending.push_back((next, !side));
                    }
                    Some(other) if other == side => return None,
                    Some(_) => {}
                }
            }
        }
    }
    label.into_iter().collect()
}

/// Maximum number of pairs, ignoring weights. Unit-capacity max flow with
/// Dinic runs in O(E * sqrt(V)), the same bound as Hopcroft-Karp.
#[must_use]
pub fn max_cardinality_matching<G>(graph: &G) -> Option<Matching>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let labels = bipartite_labeling(graph)?;
    let n = graph.num_nodes();
    let (source, sink) = (n, n + 1);
    let mut network = DirectedGraph::<f64>::new(n + 2);
    let mut connect = |from, to| {
        network
            .insert_edge(from, to, 1.0)
            .expect("node is in range");
    };

    for (node, &is_left) in labels.iter().enumerate() {
        if is_left {
            connect(source, node);
            for (other, _) in graph.neighbors(node) {
                connect(node, other);
            }
        } else {
            connect(node, sink);
        }
    }

    let mut matching = Matching::empty(n);
    for edge in dinic(&network, source, sink).flows {
        let (a, b) = (edge.from(), edge.to());
        if a < n && b < n {
            let weight = graph.weight(a, b).copied().expect("matched edge exists");
            matching.add_edge(a, b, weight.into());
        }
    }
    Some(matching)
}

/// Maximum total weight, with any number of pairs. Successive shortest paths
/// (min cost flow) using Bellman-Ford, O(V^2 * E).
/// Weights are compared with a precision of `1e-6`.
#[must_use]
pub fn max_weight_matching<G>(graph: &G) -> Option<Matching>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let labels = bipartite_labeling(graph)?;
    let n = graph.num_nodes();
    let (source, sink) = (n, n + 1);

    // Every capacity is 1, so the residual graph is a plain directed graph:
    // using an edge reverses it and negates its cost
    let mut residual = DirectedGraph::<f64>::new(n + 2);
    let mut connect = |from, to, cost| {
        residual
            .insert_edge(from, to, cost)
            .expect("node is in range");
    };
    for (node, &is_left) in labels.iter().enumerate() {
        if is_left {
            connect(source, node, 0.0);
            for (other, &weight) in graph.neighbors(node) {
                // Integer costs keep the sums exact, avoiding fake negative cycles
                connect(node, other, -(weight.into() * 1e6).round());
            }
        } else {
            connect(node, sink, 0.0);
        }
    }

    loop {
        let paths = bellman_ford(&residual, source).expect("shortest augmentation keeps no cycle");
        // Stop once another augmenting path no longer increases the score
        if paths.dist[sink].is_none_or(|cost| cost >= 0.0) {
            break;
        }
        let path = reconstruct_path(&paths.last, sink).expect("sink is reachable");
        for step in path.windows(2) {
            let cost = residual
                .remove_edge(step[0], step[1])
                .expect("edge on the path");
            residual
                .insert_edge(step[1], step[0], -cost)
                .expect("node is in range");
        }
    }

    // Matched edges are the ones now pointing from right to left
    let mut matching = Matching::empty(n);
    for right in (0..n).filter(|&v| !labels[v]) {
        for (left, _) in residual.neighbors(right).filter(|&(v, _)| v < n) {
            let weight = graph
                .weight(left, right)
                .copied()
                .expect("matched edge exists");
            matching.add_edge(left, right, weight.into());
        }
    }
    Some(matching)
}

/// Exponential backtracking over all matchings, for small graphs and testing.
#[must_use]
pub fn matching_exhaustive<G>(graph: &G) -> Option<Matching>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let labels = bipartite_labeling(graph)?;
    let mut current = Matching::empty(graph.num_nodes());
    let mut best = current.clone();
    search(graph, &labels, 0, &mut current, &mut best);
    Some(best)
}

fn search<G>(graph: &G, labels: &[bool], node: NodeId, current: &mut Matching, best: &mut Matching)
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    if node == labels.len() {
        // Copy only when a better matching is found
        if current.score > best.score {
            best.clone_from(current);
        }
        return;
    }

    // Option 1: leave this node unmatched
    search(graph, labels, node + 1, current, best);

    // Option 2: match a left node with any free neighbor
    if labels[node] {
        for (other, &weight) in graph.neighbors(node) {
            if current.partner[other].is_none() {
                current.add_edge(node, other, weight.into());
                search(graph, labels, node + 1, current, best);
                current.remove_edge(node, other, weight.into());
            }
        }
    }
}

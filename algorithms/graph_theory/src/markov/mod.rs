//! Random walks and Markov chains on graphs with probability weights.

use std::{collections::BTreeMap, error::Error, fmt};

use rand::Rng;

use crate::graph::{DirectedGraph, Graph, NodeId};

const TOLERANCE: f64 = 1e-10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkError {
    NotProbabilityGraph,
    StartOutOfRange,
}

impl fmt::Display for WalkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotProbabilityGraph => "outgoing weights must be probabilities summing to 1",
            Self::StartOutOfRange => "start node is out of range",
        })
    }
}

impl Error for WalkError {}

/// Every node needs outgoing weights in `[0, 1]` that sum to 1.
#[must_use]
pub fn is_valid_probability_graph<G>(graph: &G) -> bool
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    (0..graph.num_nodes()).all(|node| {
        let mut total = 0.0;
        let in_range = graph.neighbors(node).all(|(_, &w)| {
            let p: f64 = w.into();
            total += p;
            (0.0..=1.0).contains(&p)
        });
        // A node without edges has a total of 0 and fails here
        in_range && (total - 1.0).abs() <= TOLERANCE
    })
}

/// One step of the chain, `v[t + 1] = v[t] * P`. O(V + E) on adjacency lists.
///
/// # Panics
/// Panics if `current` does not have one entry per node.
#[must_use]
pub fn step_distribution<G>(graph: &G, current: &[f64]) -> Vec<f64>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    assert_eq!(
        current.len(),
        graph.num_nodes(),
        "wrong distribution length"
    );

    let mut next = vec![0.0; current.len()];
    for (from, &mass) in current.iter().enumerate() {
        for (to, &p) in graph.neighbors(from) {
            next[to] += mass * p.into();
        }
    }
    next
}

/// Picks an index with the given probability (inverse transform sampling).
/// Returns `None` if there are no items.
pub fn sample<T>(items: impl IntoIterator<Item = (T, f64)>, rng: &mut impl Rng) -> Option<T> {
    let target: f64 = rng.random(); // uniform in [0, 1)
    let mut cumulative = 0.0;
    let mut fallback = None;

    for (item, p) in items {
        cumulative += p;
        if target < cumulative {
            return Some(item);
        }
        // Covers a total slightly below 1 caused by rounding
        if p > 0.0 {
            fallback = Some(item);
        }
    }
    fallback
}

/// Simulates a walk of `len` nodes, including `start`.
///
/// # Errors
/// Fails if `start` is out of range or the weights are not probabilities.
pub fn random_walk<G>(
    graph: &G,
    start: NodeId,
    len: usize,
    rng: &mut impl Rng,
) -> Result<Vec<NodeId>, WalkError>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    if start >= graph.num_nodes() {
        return Err(WalkError::StartOutOfRange);
    }
    if !is_valid_probability_graph(graph) {
        return Err(WalkError::NotProbabilityGraph);
    }

    // The next node depends only on the current one (Markov property)
    Ok(std::iter::successors(Some(start), |&node| {
        sample(graph.neighbors(node).map(|(to, &p)| (to, p.into())), rng)
    })
    .take(len)
    .collect())
}

fn num_nodes_in(walks: &[Vec<NodeId>]) -> usize {
    walks.iter().flatten().max().map_or(0, |&max| max + 1)
}

/// Estimates transition probabilities as `count(i -> j) / count(i -> any)`.
/// Nodes never seen leaving get no edges.
#[must_use]
pub fn estimate_graph(walks: &[Vec<NodeId>]) -> DirectedGraph<f64> {
    // Count every observed transition, then normalize per source node
    let mut counts = BTreeMap::<(NodeId, NodeId), u32>::new();
    let mut totals = vec![0_u32; num_nodes_in(walks)];
    for step in walks.iter().flat_map(|walk| walk.windows(2)) {
        *counts.entry((step[0], step[1])).or_default() += 1;
        totals[step[0]] += 1;
    }

    let mut graph = DirectedGraph::new(totals.len());
    for ((from, to), count) in counts {
        graph
            .insert_edge(from, to, f64::from(count) / f64::from(totals[from]))
            .expect("nodes are in range");
    }
    graph
}

/// Estimates the start distribution from the first node of every walk.
#[must_use]
pub fn estimate_start(walks: &[Vec<NodeId>]) -> Vec<f64> {
    let mut counts = vec![0.0; num_nodes_in(walks)];
    let starts: Vec<NodeId> = walks.iter().filter_map(|w| w.first().copied()).collect();
    for &start in &starts {
        counts[start] += 1.0 / starts.len() as f64;
    }
    counts
}

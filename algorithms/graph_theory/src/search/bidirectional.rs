//! Searches that grow from both ends at once.
//!
//! `backward` must be the reverse of `forward`: pass the same graph twice if it
//! is undirected, or use `transpose` once and reuse it for a directed graph.

use std::collections::BinaryHeap;

use crate::{
    graph::{Graph, INF, NodeId},
    min_heap::MinEntry,
};

/// One direction of the search.
struct Side {
    dist: Vec<f64>,
    last: Vec<Option<NodeId>>, // previous node, seen from this side's origin
}

impl Side {
    fn new(num_nodes: usize, origin: NodeId) -> Self {
        let mut dist = vec![INF; num_nodes];
        dist[origin] = 0.0;
        Self {
            dist,
            last: vec![None; num_nodes],
        }
    }

    /// Nodes from `from` back to the origin.
    fn chain(&self, from: NodeId) -> impl Iterator<Item = NodeId> {
        std::iter::successors(Some(from), |&v| self.last[v])
    }
}

fn join(front: &Side, back: &Side, meet: NodeId) -> Vec<NodeId> {
    let mut path: Vec<NodeId> = front.chain(meet).collect();
    path.reverse();
    path.extend(back.chain(meet).skip(1));
    path
}

/// A path with the fewest edges, `None` if `goal` is unreachable or a node is
/// out of range.
///
/// # Panics
/// Panics if the two graphs have different sizes.
#[must_use]
pub fn bidirectional_bfs<F: Graph, B: Graph>(
    forward: &F,
    backward: &B,
    start: NodeId,
    goal: NodeId,
) -> Option<Vec<NodeId>> {
    let n = forward.num_nodes();
    assert_eq!(n, backward.num_nodes(), "graphs must match");
    if start >= n || goal >= n {
        return None;
    }
    if start == goal {
        return Some(vec![start]);
    }

    let mut front = Side::new(n, start);
    let mut back = Side::new(n, goal);
    let mut front_layer = vec![start];
    let mut back_layer = vec![goal];

    while !front_layer.is_empty() && !back_layer.is_empty() {
        // Grow the smaller frontier by one whole layer
        let meet = if front_layer.len() <= back_layer.len() {
            expand(forward, &mut front_layer, &mut front, &back)
        } else {
            expand(backward, &mut back_layer, &mut back, &front)
        };
        if let Some(meet) = meet {
            return Some(join(&front, &back, meet));
        }
    }
    None
}

/// Returns the best meeting node found in this layer. The whole layer is
/// finished first, because the first contact is not always the shortest.
fn expand<G: Graph>(
    graph: &G,
    layer: &mut Vec<NodeId>,
    side: &mut Side,
    other: &Side,
) -> Option<NodeId> {
    let mut next = Vec::new();
    let mut best: Option<(f64, NodeId)> = None;

    for &u in layer.iter() {
        for (v, _) in graph.neighbors(u) {
            if side.dist[v] != INF {
                continue;
            }
            side.dist[v] = side.dist[u] + 1.0;
            side.last[v] = Some(u);
            next.push(v);

            let total = side.dist[v] + other.dist[v];
            if total < best.map_or(INF, |(cost, _)| cost) {
                best = Some((total, v));
            }
        }
    }

    *layer = next;
    best.map(|(_, node)| node)
}

/// Cheapest path and its cost, `None` if `goal` is unreachable or a node is
/// out of range.
///
/// # Panics
/// Panics if the graphs have different sizes or an examined weight is negative
/// or NaN.
#[must_use]
pub fn bidirectional_dijkstra<F, B>(
    forward: &F,
    backward: &B,
    start: NodeId,
    goal: NodeId,
) -> Option<(f64, Vec<NodeId>)>
where
    F: Graph,
    F::Weight: Copy + Into<f64>,
    B: Graph,
    B::Weight: Copy + Into<f64>,
{
    let n = forward.num_nodes();
    assert_eq!(n, backward.num_nodes(), "graphs must match");
    if start >= n || goal >= n {
        return None;
    }

    let mut front = Side::new(n, start);
    let mut back = Side::new(n, goal);
    let mut front_heap = BinaryHeap::from([MinEntry {
        cost: 0.0,
        node: start,
    }]);
    let mut back_heap = BinaryHeap::from([MinEntry {
        cost: 0.0,
        node: goal,
    }]);
    let mut best = (start == goal).then_some((0.0, start));

    while let (Some(f), Some(b)) = (front_heap.peek(), back_heap.peek()) {
        // No undiscovered path can be cheaper than the two tops combined
        if best.is_some_and(|(cost, _)| f.cost + b.cost >= cost) {
            break;
        }
        if f.cost <= b.cost {
            settle(forward, &mut front_heap, &mut front, &back, &mut best);
        } else {
            settle(backward, &mut back_heap, &mut back, &front, &mut best);
        }
    }

    best.map(|(cost, meet)| (cost, join(&front, &back, meet)))
}

/// Pops one node and relaxes its edges, updating the best meeting point.
fn settle<G>(
    graph: &G,
    heap: &mut BinaryHeap<MinEntry>,
    side: &mut Side,
    other: &Side,
    best: &mut Option<(f64, NodeId)>,
) where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let Some(MinEntry { cost, node }) = heap.pop() else {
        return;
    };
    if cost > side.dist[node] {
        return; // outdated entry
    }

    for (next, &weight) in graph.neighbors(node) {
        let weight: f64 = weight.into();
        assert!(weight >= 0.0, "Dijkstra needs non-negative weights");

        let candidate = cost + weight;
        if candidate < side.dist[next] {
            side.dist[next] = candidate;
            side.last[next] = Some(node);
            heap.push(MinEntry {
                cost: candidate,
                node: next,
            });

            let total = candidate + other.dist[next];
            if total < best.map_or(INF, |(c, _)| c) {
                *best = Some((total, next));
            }
        }
    }
}

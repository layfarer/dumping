use std::{
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

use crate::graph::{Graph, NodeId, reconstruct_path};

use super::{ShortestPaths, dijkstra::Entry};

const INF: f64 = f64::INFINITY;

#[must_use]
/// Complexity: O(1) time and space.
pub fn euclidean_dist((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> f64 {
    (x1 - x2).hypot(y1 - y2)
}

/// Greedy best-first search: always expands the node with the smallest `h`.
/// Path found not necessarily the shortest.
/// Return the predecessor array.
/// Complexity: O((V + E) log V) time and O(V + E) space for adjacency-list graphs.
///
/// # Panics
/// Panic if `h` does not have one entry per node.
#[must_use]
pub fn greedy_search<G: Graph>(
    graph: &G,
    h: &[f64],
    start: NodeId,
    goal: NodeId,
) -> Vec<Option<NodeId>> {
    let n = graph.num_nodes();
    assert_eq!(h.len(), n, "need one heuristic value per node");

    let mut last = vec![None; n];
    let mut seen = vec![false; n];
    let mut heap = BinaryHeap::new();
    if start < n {
        seen[start] = true;
        heap.push(Entry {
            cost: h[start],
            node: start,
        });
    }

    while let Some(Entry { node, .. }) = heap.pop() {
        if node == goal {
            break;
        }
        for (next, _) in graph.neighbors(node) {
            if !std::mem::replace(&mut seen[next], true) {
                last[next] = Some(node);
                heap.push(Entry {
                    cost: h[next],
                    node: next,
                });
            }
        }
    }
    last
}

/// A*: expand the node with the smallest `cost so far + h`.
/// The path to `goal` is shortest if `h` never overestimates.
/// Entry for nodes other than `goal` may not be final.
/// Complexity: O((V + E) log V) time and O(V + E) space for adjacency-list graphs.
///
/// # Panics
/// Panic if `h` has the wrong length or an edge weight is negative or NaN.
#[must_use]
pub fn astar_search<G>(graph: &G, h: &[f64], start: NodeId, goal: NodeId) -> ShortestPaths
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    assert_eq!(h.len(), n, "need one heuristic value per node");

    let mut dist = vec![None; n];
    let mut last = vec![None; n];
    let mut heap = BinaryHeap::new();
    if start < n {
        dist[start] = Some(0.0);
        heap.push(Entry {
            cost: h[start],
            node: start,
        });
    }

    while let Some(Entry { cost, node }) = heap.pop() {
        let Some(so_far) = dist[node] else { continue };
        if cost > so_far + h[node] {
            continue;
        }
        if node == goal {
            break;
        }

        for (next, &weight) in graph.neighbors(node) {
            let weight: f64 = weight.into();
            assert!(weight >= 0.0, "A* needs non-negative weights");

            let candidate = so_far + weight;
            if dist[next].is_none_or(|best| candidate < best) {
                dist[next] = Some(candidate);
                last[next] = Some(node);
                heap.push(Entry {
                    cost: candidate + h[next],
                    node: next,
                });
            }
        }
    }

    ShortestPaths { dist, last }
}

/// A search space whose states are generated on demand.
pub trait World {
    type State: Clone + Eq + Hash;

    fn start(&self) -> Self::State;
    fn is_goal(&self, state: &Self::State) -> bool;
    fn neighbors(&self, state: &Self::State) -> impl IntoIterator<Item = (Self::State, f64)>;
    fn heuristic(&self, state: &Self::State) -> f64;
}

/// A* over an implicit graph. Return the cost and states of a shortest path.
/// Complexity: O((S + T) log S) time and O(S + T) space in the explored subgraph,
/// where S is the number of discovered states and T the generated transitions.
#[must_use]
pub fn astar_dynamic<W: World>(world: &W) -> Option<(f64, Vec<W::State>)> {
    let start = world.start();
    let mut heap = BinaryHeap::from([Entry {
        cost: world.heuristic(&start),
        node: 0,
    }]);
    let mut ids = HashMap::from([(start.clone(), 0)]);
    let mut states = vec![start];
    let mut dist = vec![0.0];
    let mut last = vec![None];

    while let Some(Entry { cost, node }) = heap.pop() {
        let state = states[node].clone();
        if cost > dist[node] + world.heuristic(&state) {
            continue;
        }
        if world.is_goal(&state) {
            let path = reconstruct_path(&last, node)?;
            return Some((
                dist[node],
                path.into_iter().map(|i| states[i].clone()).collect(),
            ));
        }

        for (next, step) in world.neighbors(&state) {
            let candidate = dist[node] + step;
            let id = *ids.entry(next).or_insert_with_key(|next| {
                states.push(next.clone());
                dist.push(INF);
                last.push(None);
                states.len() - 1
            });

            if candidate < dist[id] {
                dist[id] = candidate;
                last[id] = Some(node);
                let estimate = candidate + world.heuristic(&states[id]);
                heap.push(Entry {
                    cost: estimate,
                    node: id,
                });
            }
        }
    }
    None
}

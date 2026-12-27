use std::{collections::HashMap, hash::Hash};

use crate::{
    graph::{Graph, UndirectedGraph, reconstruct_path},
    search::bfs_path,
};

/// Finds a shortest sequence of states from `start` to `goal`, both included.
/// Every move must be reversible, because the state graph is undirected.
/// Returns `None` if `goal` is unreachable.
/// Complexity: O(S + T) time and O(S + T) space, where S is the number of
/// reachable states and T the number of generated transitions.
#[must_use]
pub fn solve<S, I>(start: S, goal: &S, moves: impl Fn(&S) -> I) -> Option<Vec<S>>
where
    S: Clone + Eq + Hash,
    I: IntoIterator<Item = S>,
{
    // Node 0 is the start state
    let mut graph = UndirectedGraph::<()>::new(1);
    let mut ids = HashMap::from([(start.clone(), 0)]);
    let mut states = vec![start];

    // `states` grows while it is scanned, until no new state is found
    let mut id = 0;
    while id < states.len() {
        for next in moves(&states[id]) {
            let next_id = *ids.entry(next).or_insert_with_key(|state| {
                states.push(state.clone());
                graph.insert_node(None)
            });
            graph
                .insert_edge(id, next_id, ())
                .expect("both states have a node");
        }
        id += 1;
    }

    let goal_id = *ids.get(goal)?;
    let path = reconstruct_path(&bfs_path(&graph, 0), goal_id)?;
    Some(path.into_iter().map(|node| states[node].clone()).collect())
}

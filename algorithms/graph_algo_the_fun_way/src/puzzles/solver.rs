use std::{
    collections::{HashMap, VecDeque},
    hash::Hash,
};

/// Find a shortest sequence of states from `start` to `goal`, both included.
/// Every move must be reversible, because the state graph is undirected.
/// Return `None` if `goal` is unreachable.
#[must_use]
pub fn solve<S, I>(start: S, goal: &S, moves: impl Fn(&S) -> I) -> Option<Vec<S>>
where
    S: Clone + Eq + Hash,
    I: IntoIterator<Item = S>,
{
    let mut last = HashMap::from([(start.clone(), None)]);
    let mut queue = VecDeque::from([start]);

    // `states` grows while it is scanned, until no state is found
    while let Some(state) = queue.pop_front() {
        if state == *goal {
            let mut path: Vec<S> = std::iter::successors(Some(&state), |s| last[*s].as_ref())
                .cloned()
                .collect();
            path.reverse();
            return Some(path);
        }

        for next in moves(&state) {
            if !last.contains_key(&next) {
                last.insert(next.clone(), Some(state.clone()));
                queue.push_back(next);
            }
        }
    }
    None
}

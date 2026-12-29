use crate::graph::{DirectedGraph, Graph, NodeId};

use super::tarjan;

/// A variable or its negation: `(index, value that makes it true)`.
pub type Literal = (usize, bool);

/// 2-SAT solved through the SCCs of the implication graph, O(vars + clauses).
#[derive(Debug, Clone)]
pub struct TwoSat {
    num_vars: usize,
    // Node `2x` means "x is true", node `2x + 1` means "x is false"
    implications: DirectedGraph<()>,
}

impl TwoSat {
    #[must_use]
    pub fn new(num_vars: usize) -> Self {
        Self {
            num_vars,
            implications: DirectedGraph::new(2 * num_vars),
        }
    }

    /// Requires `a || b`, stored as `!a -> b` and `!b -> a`.
    ///
    /// # Panics
    /// Panics if a variable index is out of range.
    pub fn add_clause(&mut self, a: Literal, b: Literal) {
        for ((from, from_value), to) in [(a, b), (b, a)] {
            self.implications
                .insert_edge(node((from, !from_value)), node(to), ())
                .expect("variable out of range");
        }
    }

    /// Returns one satisfying assignment, or `None` if there is none.
    #[must_use]
    pub fn solve(&self) -> Option<Vec<bool>> {
        // Components come out in reverse topological order: sinks first
        let mut component = vec![0; 2 * self.num_vars];
        for (id, members) in tarjan(&self.implications).into_iter().enumerate() {
            for member in members {
                component[member] = id;
            }
        }

        (0..self.num_vars)
            .map(|var| {
                let yes = component[node((var, true))];
                let no = component[node((var, false))];
                // `x` and `!x` in one SCC imply each other: unsatisfiable.
                // Otherwise pick the literal that is later in topological order.
                (yes != no).then_some(yes < no)
            })
            .collect()
    }
}

fn node((var, value): Literal) -> NodeId {
    2 * var + usize::from(!value)
}

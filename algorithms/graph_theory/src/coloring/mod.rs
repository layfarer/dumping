//! Graph coloring with the DSATUR order: always color the node that already
//! sees the most distinct neighbor colors.

mod bwg;

pub use bwg::{Color, black_white_gray};

use crate::graph::{NodeId, Undirected};

/// One color per node, and no edge joins two equal colors.
#[must_use]
pub fn is_valid_coloring<G: Undirected>(graph: &G, colors: &[usize]) -> bool {
    colors.len() == graph.num_nodes()
        && (0..colors.len()).all(|v| graph.neighbors(v).all(|(u, _)| colors[u] != colors[v]))
}

/// Fast heuristic that may use more colors than necessary.
/// Returns `None` if a self-loop makes coloring impossible.
#[must_use]
pub fn greedy_coloring<G: Undirected>(graph: &G) -> Option<Vec<usize>> {
    // With one color per node available, the search never has to backtrack
    k_coloring(graph, graph.num_nodes())
}

/// Exact coloring with at most `k` colors `0..k`, or `None` if there is none.
/// Exponential in the worst case, the problem is NP-complete for `k >= 3`.
#[must_use]
pub fn k_coloring<G: Undirected>(graph: &G, k: usize) -> Option<Vec<usize>> {
    let n = graph.num_nodes();
    if (0..n).any(|v| graph.contains_edge(v, v)) {
        return None;
    }

    let mut search = Search {
        adjacent: (0..n)
            .map(|v| graph.neighbors(v).map(|(u, _)| u).collect())
            .collect(),
        colors: vec![None; n],
        blocked: vec![vec![0; k.min(n)]; n],
        saturation: vec![0; n],
    };
    if !search.solve(0) {
        return None;
    }
    search.colors.into_iter().collect()
}

/// Smallest number of colors, `None` if the graph has a self-loop.
#[must_use]
pub fn chromatic_number<G: Undirected>(graph: &G) -> Option<usize> {
    let count = |colors: Vec<usize>| colors.into_iter().max().map_or(0, |c| c + 1);
    let mut best = count(greedy_coloring(graph)?);

    // Improve on the greedy upper bound until no better coloring exists
    while let Some(colors) = best.checked_sub(1).and_then(|k| k_coloring(graph, k)) {
        best = count(colors);
    }
    Some(best)
}

struct Search {
    adjacent: Vec<Vec<NodeId>>,
    colors: Vec<Option<usize>>,
    blocked: Vec<Vec<usize>>, // blocked[v][c]: neighbors of `v` using color `c`
    saturation: Vec<usize>,   // distinct colors around each node
}

impl Search {
    /// `used` is the number of distinct colors assigned so far.
    fn solve(&mut self, used: usize) -> bool {
        let next = (0..self.colors.len())
            .filter(|&v| self.colors[v].is_none())
            .max_by_key(|&v| (self.saturation[v], self.adjacent[v].len()));
        let Some(node) = next else { return true };

        // Unused colors are interchangeable, so trying one of them is enough
        let limit = self.blocked[node].len().min(used + 1);
        for color in 0..limit {
            if self.blocked[node][color] == 0 {
                self.assign(node, color);
                if self.solve(used.max(color + 1)) {
                    return true;
                }
                self.unassign(node, color);
            }
        }
        false
    }

    fn assign(&mut self, node: NodeId, color: usize) {
        self.colors[node] = Some(color);
        for &u in &self.adjacent[node] {
            if self.blocked[u][color] == 0 {
                self.saturation[u] += 1;
            }
            self.blocked[u][color] += 1;
        }
    }

    fn unassign(&mut self, node: NodeId, color: usize) {
        self.colors[node] = None;
        for &u in &self.adjacent[node] {
            self.blocked[u][color] -= 1;
            if self.blocked[u][color] == 0 {
                self.saturation[u] -= 1;
            }
        }
    }
}

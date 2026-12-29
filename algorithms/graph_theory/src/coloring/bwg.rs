//! Black-White-Gray coloring: proper 3-coloring of an undirected graph.

use crate::graph::{NodeId, Undirected};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Gray,
    Black,
}

const COLORS: [Color; 3] = [Color::White, Color::Gray, Color::Black];
const ANY: u8 = 0b111; // one bit per color that is still allowed

/// Returns one color per node with no two neighbors alike, or `None` if the
/// graph is not 3-colorable. Exponential in the worst case (NP-complete).
#[must_use]
pub fn black_white_gray<G: Undirected>(graph: &G) -> Option<Vec<Color>> {
    let n = graph.num_nodes();
    if (0..n).any(|v| graph.contains_edge(v, v)) {
        return None;
    }
    let adjacent: Vec<Vec<NodeId>> = (0..n)
        .map(|v| graph.neighbors(v).map(|(u, _)| u).collect())
        .collect();

    let domains = solve(&adjacent, vec![ANY; n])?;
    Some(
        domains
            .into_iter()
            .map(|d| COLORS[d.trailing_zeros() as usize])
            .collect(),
    )
}

/// `domains[v]` is the set of colors `v` may still take.
fn solve(adjacent: &[Vec<NodeId>], domains: Vec<u8>) -> Option<Vec<u8>> {
    // Branch on the undecided node with the fewest choices, then highest degree
    let next = (0..domains.len())
        .filter(|&v| domains[v].count_ones() > 1)
        .min_by_key(|&v| (domains[v].count_ones(), usize::MAX - adjacent[v].len()));
    let Some(node) = next else {
        return Some(domains);
    };

    (0..3)
        .map(|c| 1_u8 << c)
        .filter(|bit| domains[node] & bit != 0)
        .find_map(|bit| {
            let mut trial = domains.clone();
            assign(adjacent, &mut trial, node, bit).then(|| solve(adjacent, trial))?
        })
}

/// Fixes a color and propagates it. Returns `false` on a contradiction.
fn assign(adjacent: &[Vec<NodeId>], domains: &mut [u8], node: NodeId, bit: u8) -> bool {
    domains[node] = bit;
    let mut pending = vec![node];

    while let Some(u) = pending.pop() {
        let taken = domains[u];
        for &v in &adjacent[u] {
            if domains[v] & taken == 0 {
                continue;
            }
            domains[v] &= !taken;
            match domains[v].count_ones() {
                0 => return false,
                // Only one color left: it is forced, so propagate it too
                1 => pending.push(v),
                _ => {}
            }
        }
    }
    true
}

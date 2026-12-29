use crate::graph::Graph;

use super::{NegativeCycle, floyd_warshall};

/// The largest shortest path cost over all ordered pairs of nodes.
/// Returns `Ok(None)` if the graph is empty or some node cannot reach another.
///
/// # Errors
/// Returns [`NegativeCycle`] if the graph has one.
pub fn diameter<G>(graph: &G) -> Result<Option<f64>, NegativeCycle>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let all = floyd_warshall(graph)?;
    let n = graph.num_nodes();

    // Any unreachable pair turns the whole result into `None`
    let mut longest: Option<f64> = None;
    for from in 0..n {
        for to in 0..n {
            let Some(cost) = all.dist(from, to) else {
                return Ok(None);
            };
            longest = Some(longest.map_or(cost, |best| best.max(cost)));
        }
    }
    Ok(longest)
}

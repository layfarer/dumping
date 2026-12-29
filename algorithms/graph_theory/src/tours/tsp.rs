use crate::{
    graph::{Graph, INF, NodeId},
    search::euclidean_dist,
};

const MAX_NODES: usize = 20;

/// Held-Karp, O(2^V * V^2). Returns the cost and a cheapest tour starting and
/// ending at node 0, or `None` if the graph has no Hamiltonian cycle.
///
/// # Panics
/// Panics if the graph has more than 20 nodes.
#[must_use]
pub fn tsp_exact<G>(graph: &G) -> Option<(f64, Vec<NodeId>)>
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    assert!(n <= MAX_NODES, "too many nodes for Held-Karp");
    if n == 0 {
        return Some((0.0, Vec::new()));
    }

    // cost[mask * n + v]: cheapest path from 0 through `mask` ending at `v`
    let full = (1_usize << n) - 1;
    let mut cost = vec![INF; (full + 1) * n];
    let mut parent = vec![0; (full + 1) * n];
    cost[n] = 0.0; // mask = {0}, v = 0

    // Only masks containing node 0 (odd numbers) are reachable
    for mask in (1..=full).step_by(2) {
        for v in 0..n {
            let so_far = cost[mask * n + v];
            if so_far == INF {
                continue;
            }
            for (next, &weight) in graph.neighbors(v) {
                if mask & (1 << next) != 0 {
                    continue;
                }
                let state = (mask | (1 << next)) * n + next;
                let candidate = so_far + weight.into();
                if candidate < cost[state] {
                    cost[state] = candidate;
                    parent[state] = v;
                }
            }
        }
    }

    // Close the tour back to node 0
    let (total, mut node) = (0..n)
        .filter_map(|v| {
            let back: f64 = graph.weight(v, 0).copied()?.into();
            Some((cost[full * n + v] + back, v))
        })
        .filter(|&(total, _)| total < INF)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;

    let mut mask = full;
    let mut tour = vec![0];
    while mask != 1 {
        tour.push(node);
        let previous = parent[mask * n + node];
        mask ^= 1 << node;
        node = previous;
    }
    tour.push(0);
    tour.reverse();
    Some((total, tour))
}

/// Nearest neighbor followed by 2-opt, for points in the plane. Fast and
/// usually close to optimal, without a guarantee. Returns the visiting order,
/// the tour closes from the last point back to the first.
#[must_use]
pub fn tsp_heuristic(points: &[(f64, f64)]) -> Vec<NodeId> {
    let n = points.len();
    let dist = |a: NodeId, b: NodeId| euclidean_dist(points[a], points[b]);

    // Build: always move to the closest unvisited point
    let mut tour: Vec<NodeId> = (0..n).collect();
    for i in 1..n {
        let previous = tour[i - 1];
        if let Some(offset) = (0..n - i)
            .min_by(|&a, &b| dist(previous, tour[i + a]).total_cmp(&dist(previous, tour[i + b])))
        {
            tour.swap(i, i + offset);
        }
    }

    // Improve: reverse a segment whenever that shortens the two edges at its ends
    let mut improved = true;
    while improved {
        improved = false;
        for i in 1..n {
            for j in i + 1..n {
                let (a, b) = (tour[i - 1], tour[i]);
                let (c, d) = (tour[j], tour[(j + 1) % n]);
                if dist(a, c) + dist(b, d) + 1e-9 < dist(a, b) + dist(c, d) {
                    tour[i..=j].reverse();
                    improved = true;
                }
            }
        }
    }
    tour
}

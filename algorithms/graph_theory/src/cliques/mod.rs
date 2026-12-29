//! Cliques, independent sets and vertex covers. The exact searches are
//! exponential, because the general problems are NP-hard.

use std::collections::BTreeSet;

use crate::{
    graph::{NodeId, Undirected},
    matching::{bipartite_labeling, max_cardinality_matching},
};

type Adjacency = Vec<BTreeSet<NodeId>>;

/// Every pair of distinct nodes is connected.
#[must_use]
pub fn is_clique<G: Undirected>(graph: &G, nodes: &[NodeId]) -> bool {
    nodes
        .iter()
        .all(|&a| nodes.iter().all(|&b| a == b || graph.contains_edge(a, b)))
}

/// No edge joins two of the nodes.
#[must_use]
pub fn is_independent_set<G: Undirected>(graph: &G, nodes: &[NodeId]) -> bool {
    nodes
        .iter()
        .all(|&a| nodes.iter().all(|&b| !graph.contains_edge(a, b)))
}

/// Every edge has at least one endpoint among the nodes.
#[must_use]
pub fn is_vertex_cover<G: Undirected>(graph: &G, nodes: &[NodeId]) -> bool {
    let chosen: BTreeSet<_> = nodes.iter().collect();
    graph
        .edges()
        .all(|e| chosen.contains(&e.from()) || chosen.contains(&e.to()))
}

/// Neighbor sets without self-loops.
fn adjacency<G: Undirected>(graph: &G) -> Adjacency {
    (0..graph.num_nodes())
        .map(|v| {
            graph
                .neighbors(v)
                .map(|(u, _)| u)
                .filter(|&u| u != v)
                .collect()
        })
        .collect()
}

/// Bron-Kerbosch with pivoting. `clique` is extended by `candidates`, while
/// `excluded` holds nodes whose cliques were already reported.
/// `report` returns the size that later cliques have to beat.
fn bron_kerbosch(
    adj: &Adjacency,
    clique: &mut Vec<NodeId>,
    mut candidates: BTreeSet<NodeId>,
    mut excluded: BTreeSet<NodeId>,
    floor: &mut usize,
    report: &mut impl FnMut(&[NodeId]) -> usize,
) {
    if candidates.is_empty() && excluded.is_empty() {
        *floor = report(clique);
        return;
    }
    // Bound: even taking every candidate cannot beat the floor
    if clique.len() + candidates.len() <= *floor {
        return;
    }

    // Only branch on nodes that are not neighbors of the pivot
    let pivot = candidates
        .union(&excluded)
        .copied()
        .max_by_key(|&u| adj[u].intersection(&candidates).count());
    let branches: Vec<NodeId> = candidates
        .iter()
        .copied()
        .filter(|v| pivot.is_none_or(|u| !adj[u].contains(v)))
        .collect();

    for v in branches {
        clique.push(v);
        bron_kerbosch(
            adj,
            clique,
            candidates.intersection(&adj[v]).copied().collect(),
            excluded.intersection(&adj[v]).copied().collect(),
            floor,
            report,
        );
        clique.pop();
        candidates.remove(&v);
        excluded.insert(v);
    }
}

fn largest_clique(adj: &Adjacency, candidates: BTreeSet<NodeId>) -> Vec<NodeId> {
    let mut best = Vec::new();
    bron_kerbosch(
        adj,
        &mut Vec::new(),
        candidates,
        BTreeSet::new(),
        &mut 0,
        &mut |clique| {
            if clique.len() > best.len() {
                best = clique.to_vec();
            }
            best.len()
        },
    );
    best.sort_unstable();
    best
}

/// All cliques that cannot be extended, O(3^(V/3)) of them at most.
#[must_use]
pub fn maximal_cliques<G: Undirected>(graph: &G) -> Vec<Vec<NodeId>> {
    let mut cliques = Vec::new();
    bron_kerbosch(
        &adjacency(graph),
        &mut Vec::new(),
        (0..graph.num_nodes()).collect(),
        BTreeSet::new(),
        &mut 0,
        &mut |clique| {
            let mut clique = clique.to_vec();
            clique.sort_unstable();
            cliques.push(clique);
            0 // keep every maximal clique
        },
    );
    cliques
}

/// A clique of the largest possible size.
#[must_use]
pub fn maximum_clique<G: Undirected>(graph: &G) -> Vec<NodeId> {
    largest_clique(&adjacency(graph), (0..graph.num_nodes()).collect())
}

/// An independent set of the largest possible size: a maximum clique of the
/// complement graph.
#[must_use]
pub fn maximum_independent_set<G: Undirected>(graph: &G) -> Vec<NodeId> {
    let n = graph.num_nodes();
    let adj = adjacency(graph);
    let complement: Adjacency = (0..n)
        .map(|v| (0..n).filter(|&u| u != v && !adj[v].contains(&u)).collect())
        .collect();
    // A node with a self-loop can never be part of an independent set
    let allowed = (0..n).filter(|&v| !graph.contains_edge(v, v)).collect();
    largest_clique(&complement, allowed)
}

/// A smallest vertex cover: everything outside a maximum independent set.
#[must_use]
pub fn minimum_vertex_cover<G: Undirected>(graph: &G) -> Vec<NodeId> {
    let independent: BTreeSet<_> = maximum_independent_set(graph).into_iter().collect();
    (0..graph.num_nodes())
        .filter(|v| !independent.contains(v))
        .collect()
}

/// Polynomial 2-approximation: take both ends of a maximal matching.
#[must_use]
pub fn approx_vertex_cover<G: Undirected>(graph: &G) -> Vec<NodeId> {
    let mut cover = BTreeSet::new();
    for edge in graph.edges() {
        if !cover.contains(&edge.from()) && !cover.contains(&edge.to()) {
            cover.extend([edge.from(), edge.to()]);
        }
    }
    cover.into_iter().collect()
}

/// Exact minimum vertex cover in polynomial time using König's theorem.
/// Returns `None` if the graph is not bipartite.
#[must_use]
pub fn bipartite_vertex_cover<G>(graph: &G) -> Option<Vec<NodeId>>
where
    G: Undirected,
    G::Weight: Copy + Into<f64>,
{
    let left = bipartite_labeling(graph)?;
    let partner = max_cardinality_matching(graph)?.partner;

    // Walk alternating paths from the unmatched left nodes
    let mut stack: Vec<NodeId> = (0..graph.num_nodes())
        .filter(|&v| left[v] && partner[v].is_none())
        .collect();
    let mut visited = vec![false; graph.num_nodes()];
    while let Some(node) = stack.pop() {
        if std::mem::replace(&mut visited[node], true) {
            continue;
        }
        if left[node] {
            // Left to right uses unmatched edges
            let free = graph.neighbors(node).map(|(u, _)| u);
            stack.extend(free.filter(|&u| partner[node] != Some(u)));
        } else {
            // Right to left uses the matched edge
            stack.extend(partner[node]);
        }
    }

    Some(
        (0..graph.num_nodes())
            .filter(|&v| left[v] != visited[v])
            .collect(),
    )
}

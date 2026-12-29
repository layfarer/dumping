use crate::graph::{NodeId, Undirected};

/// DFS data shared by bridge and articulation point detection.
struct LowLink {
    disc: Vec<Option<usize>>, // discovery order, `None` if not visited yet
    low: Vec<usize>,          // earliest order reachable from the subtree
    parent: Vec<Option<NodeId>>,
    time: usize,
}

impl LowLink {
    /// Runs DFS over every component, O(V + E).
    fn compute<G: Undirected>(graph: &G) -> Self {
        let n = graph.num_nodes();
        let mut stats = Self {
            disc: vec![None; n],
            low: vec![0; n],
            parent: vec![None; n],
            time: 0,
        };

        for root in 0..n {
            if stats.disc[root].is_none() {
                stats.visit(graph, root);
            }
        }
        stats
    }

    fn visit<G: Undirected>(&mut self, graph: &G, node: NodeId) {
        self.disc[node] = Some(self.time);
        self.low[node] = self.time;
        self.time += 1;

        for (next, _) in graph.neighbors(node) {
            match self.disc[next] {
                // Tree edge: finish the child first, then inherit its reach
                None => {
                    self.parent[next] = Some(node);
                    self.visit(graph, next);
                    self.low[node] = self.low[node].min(self.low[next]);
                }
                // Back edge: anything visited, except the edge to the parent
                Some(order) if self.parent[node] != Some(next) => {
                    self.low[node] = self.low[node].min(order);
                }
                Some(_) => {}
            }
        }
    }

    /// Every DFS tree edge as `(parent, child)`.
    fn tree_edges(&self) -> impl Iterator<Item = (NodeId, NodeId)> {
        self.parent
            .iter()
            .enumerate()
            .filter_map(|(child, &parent)| parent.map(|p| (p, child)))
    }
}

/// Edges whose removal disconnects their component, as `(parent, child)`.
#[must_use]
pub fn find_bridges<G: Undirected>(graph: &G) -> Vec<(NodeId, NodeId)> {
    let stats = LowLink::compute(graph);

    // The child's subtree cannot reach anything above the child itself
    stats
        .tree_edges()
        .filter(|&(u, v)| Some(stats.low[v]) > stats.disc[u])
        .collect()
}

/// Nodes whose removal disconnects their component, in ascending order.
#[must_use]
pub fn find_articulation_points<G: Undirected>(graph: &G) -> Vec<NodeId> {
    let stats = LowLink::compute(graph);
    let mut is_cut = vec![false; graph.num_nodes()];
    let mut root_children = vec![0_usize; graph.num_nodes()];

    for (u, v) in stats.tree_edges() {
        if stats.parent[u].is_none() {
            // A root is a cut vertex only with two or more DFS children
            root_children[u] += 1;
            is_cut[u] = root_children[u] >= 2;
        } else if Some(stats.low[v]) >= stats.disc[u] {
            // The child's subtree cannot get above `u`
            is_cut[u] = true;
        }
    }

    (0..is_cut.len()).filter(|&v| is_cut[v]).collect()
}

use super::graph::NodeOutOfRange;
use super::node::NodeId;

pub const INF: f32 = f32::INFINITY;

#[derive(Debug, Clone)]
struct GraphMatrix {
    num_nodes: usize,
    undirected: bool,
    weights: Vec<f32>, // row-major, `INF` means no edge
}

impl GraphMatrix {
    #[must_use]
    pub fn new(num_nodes: usize, undirected: bool) -> Self {
        let len = num_nodes
            .checked_mul(num_nodes)
            .expect("adjacency matrix too large");
        Self {
            num_nodes,
            undirected,
            weights: vec![INF; len],
        }
    }

    #[must_use]
    pub const fn num_nodes(&self) -> usize {
        self.num_nodes
    }

    #[must_use]
    pub fn weight(&self, from: NodeId, to: NodeId) -> Option<f32> {
        let w = self.weights[self.index(from, to).ok()?];
        (w != INF).then_some(w)
    }

    pub fn insert_edge(
        &mut self,
        from: NodeId,
        to: NodeId,
        weight: f32,
    ) -> Result<(), NodeOutOfRange> {
        assert!(weight < INF, "weight must be less than INF and not NaN");

        let forward = self.index(from, to)?;
        self.weights[forward] = weight;

        if self.undirected {
            let backward = self.index(to, from)?;
            self.weights[backward] = weight;
        }
        Ok(())
    }

    pub fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<f32> {
        let removed = self.weight(from, to)?;

        let forward = self.index(from, to).ok()?;
        self.weights[forward] = INF;

        if self.undirected {
            let backward = self.index(to, from).ok()?;
            self.weights[backward] = INF;
        }
        Some(removed)
    }

    /// Iterate over `(destination, weight)` pairs of `from`
    pub fn neighbors(&self, from: NodeId) -> impl Iterator<Item = (NodeId, f32)> {
        let n = self.num_nodes;
        let from = from as usize;
        let row: &[f32] = if from < n {
            &self.weights[from * n..][..n]
        } else {
            &[]
        };

        (0..).zip(row.iter().copied()).filter(|&(_, w)| w != INF)
    }

    fn index(&self, from: NodeId, to: NodeId) -> Result<usize, NodeOutOfRange> {
        for node in [from, to] {
            if node >= self.num_nodes {
                return Err(NodeOutOfRange(node));
            }
        }
        Ok(from * self.num_nodes + to)
    }
}

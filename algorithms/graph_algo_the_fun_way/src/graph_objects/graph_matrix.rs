use super::graph::NodeOutOfRange;

pub const INF: f32 = f32::INFINITY;

#[derive(Debug, Clone)]
struct GraphMatrix {
    num_nodes: usize,
    undirected: bool,
    weights: Vec<f32>, // row-major, `INF` means no edge
}

impl GraphMatrix {
    #[must_use]
    pub fn new(num_nodes: u32, undirected: bool) -> Self {
        let n = num_nodes as usize;
        let len = n.checked_mul(n).expect("adjacency matrix too large");
        Self {
            num_nodes: n,
            undirected,
            weights: vec![INF; len],
        }
    }

    #[must_use]
    pub const fn num_nodes(&self) -> usize {
        self.num_nodes
    }

    #[must_use]
    pub fn weight(&self, from: u32, to: u32) -> Option<f32> {
        let w = self.weights[self.index(from, to).ok()?];
        (w != INF).then_some(w)
    }

    pub fn insert_edge(&mut self, from: u32, to: u32, weight: f32) -> Result<(), NodeOutOfRange> {
        assert!(weight < INF, "weight must be less than INF and not NaN");

        let forward = self.index(from, to)?;
        self.weights[forward] = weight;

        if self.undirected {
            let backward = self.index(to, from)?;
            self.weights[backward] = weight;
        }
        Ok(())
    }

    pub fn remove_edge(&mut self, from: u32, to: u32) -> Option<f32> {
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
    pub fn neighbors(&self, from: u32) -> impl Iterator<Item = (u32, f32)> {
        let n = self.num_nodes;
        let from = from as usize;
        let row: &[f32] = if from < n {
            &self.weights[from * n..][..n]
        } else {
            &[]
        };

        (0..).zip(row.iter().copied()).filter(|&(_, w)| w != INF)
    }

    fn index(&self, from: u32, to: u32) -> Result<usize, NodeOutOfRange> {
        for node in [from, to] {
            if node as usize >= self.num_nodes {
                return Err(NodeOutOfRange(node));
            }
        }
        Ok(from as usize * self.num_nodes + to as usize)
    }
}

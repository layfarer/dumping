use super::graph::NodeOutOfRange;

#[derive(Debug, Clone)]
struct GraphMatrix {
    num_nodes: usize,
    undirected: bool,
    weights: Vec<Option<f32>>,
}

impl GraphMatrix {
    #[must_use]
    pub fn new(num_nodes: u32, undirected: bool) -> Self {
        let n = num_nodes as usize;
        let len = n.checked_mul(n).expect("adjacency matrix too large");
        Self {
            num_nodes: n,
            undirected,
            weights: vec![None; len],
        }
    }

    #[must_use]
    pub const fn num_nodes(&self) -> usize {
        self.num_nodes
    }

    #[must_use]
    pub fn weight(&self, from: u32, to: u32) -> Option<f32> {
        self.weights[self.index(from, to).ok()?]
    }

    pub fn insert_edge(&mut self, from: u32, to: u32, weight: f32) -> Result<(), NodeOutOfRange> {
        let forward = self.index(from, to)?;
        self.weights[forward] = Some(weight);

        if self.undirected {
            let backward = self.index(to, from)?;
            self.weights[backward] = Some(weight);
        }
        Ok(())
    }

    pub fn remove_edge(&mut self, from: u32, to: u32) -> Option<f32> {
        let forward = self.index(from, to).ok()?;
        let removed = self.weights[forward].take()?;
        if self.undirected {
            let backward = self.index(to, from).ok()?;
            self.weights[backward].take()?;
        }
        Some(removed)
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

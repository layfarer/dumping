use super::{Edge, Graph, NodeId, NodeOutOfRange};

/// Sentinel meaning "no edge".
pub const INF: f32 = f32::INFINITY;

pub type DirectedMatrixGraph = MatrixGraph<true>;
pub type UndirectedMatrixGraph = MatrixGraph<false>;

#[derive(Debug, Clone)]
pub struct MatrixGraph<const DIRECTED: bool> {
    labels: Vec<Option<i32>>, // one entry per node
    weights: Vec<f32>,        // row-major, `INF` means no edge
}

impl<const DIRECTED: bool> MatrixGraph<DIRECTED> {
    #[must_use]
    pub fn new(num_nodes: usize) -> Self {
        let len = num_nodes
            .checked_mul(num_nodes)
            .expect("adjacency matrix too large");
        Self {
            labels: vec![None; num_nodes],
            weights: vec![INF; len],
        }
    }

    #[must_use]
    pub fn label(&self, node: NodeId) -> Option<i32> {
        self.labels.get(node).copied().flatten()
    }

    /// Row of `node`, or an empty slice if it is out of range.
    fn row(&self, node: NodeId) -> &[f32] {
        let n = self.labels.len();
        if node < n {
            &self.weights[node * n..][..n]
        } else {
            &[]
        }
    }

    fn index(&self, from: NodeId, to: NodeId) -> Result<usize, NodeOutOfRange> {
        let n = self.labels.len();
        for node in [from, to] {
            if node >= n {
                return Err(NodeOutOfRange(node));
            }
        }
        Ok(from * n + to)
    }
}

impl<const DIRECTED: bool> Graph for MatrixGraph<DIRECTED> {
    type Weight = f32;

    fn num_nodes(&self) -> usize {
        self.labels.len()
    }

    /// cost O(n^2)  because the whole matrix is rebuilt.
    fn insert_node(&mut self, label: Option<i32>) -> NodeId {
        let old = self.labels.len();
        let new = old + 1;
        let mut weights = vec![INF; new.checked_mul(new).expect("adj matrix too large")];

        for from in 0..old {
            weights[from * new..][..old].copy_from_slice(self.row(from));
        }

        self.weights = weights;
        self.labels.push(label);
        old
    }

    /// # Panics
    /// Panic if `weight` is NaN or not less than `INF`.
    fn insert_edge(
        &mut self,
        from: NodeId,
        to: NodeId,
        weight: f32,
    ) -> Result<Option<f32>, NodeOutOfRange> {
        assert!(weight < INF, "weight must be less than INF and not NaN");

        let forward = self.index(from, to)?;
        let old = std::mem::replace(&mut self.weights[forward], weight);

        if !DIRECTED {
            let backward = self.index(to, from)?;
            self.weights[backward] = weight;
        }
        Ok((old != INF).then_some(old))
    }

    fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<f32> {
        let forward = self.index(from, to).ok()?;
        let old = std::mem::replace(&mut self.weights[forward], INF);

        if !DIRECTED {
            let backward = self.index(to, from).ok()?;
            self.weights[backward] = INF;
        }
        (old != INF).then_some(old)
    }

    fn weight(&self, from: NodeId, to: NodeId) -> Option<&f32> {
        let idx = self.index(from, to).ok()?;
        Some(&self.weights[idx]).filter(|&&w| w != INF)
    }

    fn neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &f32)> {
        self.row(node)
            .iter()
            .enumerate()
            .filter(|&(_, &w)| w != INF)
    }

    fn edges(&self) -> impl Iterator<Item = Edge<&f32>> {
        (0..self.labels.len()).flat_map(move |from| {
            self.neighbors(from)
                // Undirected: keep only the upper triangle and the diagonal
                .filter(move |&(to, _)| DIRECTED || from <= to)
                .map(move |(to, w)| Edge::new(from, to, w))
        })
    }
}

impl super::Undirected for UndirectedMatrixGraph {}

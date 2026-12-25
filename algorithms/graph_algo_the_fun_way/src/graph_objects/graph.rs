use super::{
    edge::Edge,
    node::{Node, NodeId},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeOutOfRange(pub NodeId);

impl std::fmt::Display for NodeOutOfRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "node index {} is out of range", self.0)
    }
}

impl std::error::Error for NodeOutOfRange {}

#[derive(Debug, Clone)]
pub struct Graph<W> {
    nodes: Vec<Node<W>>,
    undirected: bool,
}

impl<W> Graph<W> {
    #[must_use]
    pub fn new(num_nodes: u32, undirected: bool) -> Self {
        let nodes = (0..num_nodes)
            .map(|idx| Node::new(idx as NodeId, None))
            .collect();
        Self { nodes, undirected }
    }

    #[must_use]
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn node(&self, idx: NodeId) -> Option<&Node<W>> {
        self.nodes.get(idx)
    }

    pub fn insert_node(&mut self, label: Option<i32>) -> NodeId {
        let idx = self.nodes.len();
        self.nodes.push(Node::new(idx, label));
        idx
    }

    #[must_use]
    pub fn edge(&self, from: NodeId, to: NodeId) -> Option<&Edge<W>> {
        self.nodes.get(from)?.edge(to)
    }

    #[must_use]
    pub fn contains_edge(&self, from: NodeId, to: NodeId) -> bool {
        self.edge(from, to).is_some()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Edge<W>> {
        self.nodes.iter().flat_map(Node::edges)
    }

    pub fn insert_edge(&mut self, from: NodeId, to: NodeId, weight: W) -> Result<(), NodeOutOfRange>
    where
        W: Clone,
    {
        self.check_node(from)?;
        self.check_node(to)?;

        if self.undirected {
            self.nodes[to as usize].insert_edge(from, weight.clone());
        }
        self.nodes[from as usize].insert_edge(to, weight);
        Ok(())
    }

    pub fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<Edge<W>> {
        let removed = self.nodes.get_mut(from)?.remove_edge(to)?;
        if self.undirected {
            self.nodes[to as usize].remove_edge(from);
        }
        Some(removed)
    }

    fn check_node(&self, idx: NodeId) -> Result<(), NodeOutOfRange> {
        if (idx as usize) < self.nodes.len() {
            Ok(())
        } else {
            Err(NodeOutOfRange(idx))
        }
    }
}

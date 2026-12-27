use std::collections::{BTreeMap, BTreeSet};

use super::{Edge, Graph, NodeId, NodeOutOfRange};

#[derive(Debug, Clone)]
pub struct DNode<W> {
    label: Option<i32>,
    out_edges: BTreeMap<NodeId, W>, // destination -> weight
    in_edges: BTreeSet<NodeId>,     // sources of incoming edges
}

impl<W> DNode<W> {
    fn new(label: Option<i32>) -> Self {
        Self {
            label,
            out_edges: BTreeMap::new(),
            in_edges: BTreeSet::new(),
        }
    }

    #[must_use]
    pub const fn label(&self) -> Option<i32> {
        self.label
    }

    #[must_use]
    pub fn out_degree(&self) -> usize {
        self.out_edges.len()
    }

    #[must_use]
    pub fn in_degree(&self) -> usize {
        self.in_edges.len()
    }
}

#[derive(Debug, Clone)]
pub struct DirectedGraph<W> {
    nodes: Vec<DNode<W>>,
}

impl<W> DirectedGraph<W> {
    #[must_use]
    pub fn new(num_nodes: usize) -> Self {
        Self {
            nodes: (0..num_nodes).map(|_| DNode::new(None)).collect(),
        }
    }

    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<&DNode<W>> {
        self.nodes.get(id)
    }

    /// Sources of the edges entering `node`, with their weights.
    pub fn in_neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &W)> {
        self.nodes
            .get(node)
            .into_iter()
            .flat_map(|n| &n.in_edges)
            .map(move |&from| (from, &self.nodes[from].out_edges[&node]))
    }

    fn check(&self, id: NodeId) -> Result<(), NodeOutOfRange> {
        if id < self.nodes.len() {
            Ok(())
        } else {
            Err(NodeOutOfRange(id))
        }
    }
}

impl<W> Graph for DirectedGraph<W> {
    type Weight = W;

    fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    fn insert_node(&mut self, label: Option<i32>) -> NodeId {
        self.nodes.push(DNode::new(label));
        self.nodes.len() - 1
    }

    fn insert_edge(
        &mut self,
        from: NodeId,
        to: NodeId,
        weight: W,
    ) -> Result<Option<W>, NodeOutOfRange> {
        self.check(from)?;
        self.check(to)?;
        self.nodes[to].in_edges.insert(from);
        Ok(self.nodes[from].out_edges.insert(to, weight))
    }

    fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<W> {
        let removed = self.nodes.get_mut(from)?.out_edges.remove(&to)?;
        self.nodes[to].in_edges.remove(&from);
        Some(removed)
    }

    fn weight(&self, from: NodeId, to: NodeId) -> Option<&W> {
        self.nodes.get(from)?.out_edges.get(&to)
    }

    fn neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &Self::Weight)> {
        self.nodes
            .get(node)
            .into_iter()
            .flat_map(|n| &n.out_edges)
            .map(|(&to, w)| (to, w))
    }

    fn edges(&self) -> impl Iterator<Item = Edge<&W>> {
        self.nodes.iter().enumerate().flat_map(|(from, n)| {
            n.out_edges
                .iter()
                .map(move |(&to, w)| Edge::new(from, to, w))
        })
    }
}

impl<W> super::Directed for DirectedGraph<W> {}

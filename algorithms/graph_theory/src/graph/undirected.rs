use std::collections::BTreeMap;

use super::{Edge, Graph, NodeId, NodeOutOfRange};

#[derive(Debug, Clone)]
pub struct UNode<W> {
    edges: BTreeMap<NodeId, W>, // neighbor -> weight
}

impl<W> UNode<W> {
    fn new() -> Self {
        Self {
            edges: BTreeMap::new(),
        }
    }

    /// Number of incident edges. A self-loop counts once here.
    #[must_use]
    pub fn degree(&self) -> usize {
        self.edges.len()
    }
}

#[derive(Debug, Clone)]
pub struct UndirectedGraph<W> {
    nodes: Vec<UNode<W>>,
}

impl<W> UndirectedGraph<W> {
    #[must_use]
    pub fn new(num_nodes: usize) -> Self {
        Self {
            nodes: (0..num_nodes).map(|_| UNode::new()).collect(),
        }
    }

    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<&UNode<W>> {
        self.nodes.get(id)
    }

    fn check(&self, id: NodeId) -> Result<(), NodeOutOfRange> {
        if id < self.nodes.len() {
            Ok(())
        } else {
            Err(NodeOutOfRange(id))
        }
    }
}

// `Clone` is needed because each weight is stored on both endpoints
impl<W: Clone> Graph for UndirectedGraph<W> {
    type Weight = W;

    fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    fn insert_node(&mut self) -> NodeId {
        self.nodes.push(UNode::new());
        self.nodes.len() - 1
    }

    fn insert_edge(
        &mut self,
        a: NodeId,
        b: NodeId,
        weight: W,
    ) -> Result<Option<W>, NodeOutOfRange> {
        self.check(a)?;
        self.check(b)?;
        // A self-loop is stored only once
        if a != b {
            self.nodes[b].edges.insert(a, weight.clone());
        }
        Ok(self.nodes[a].edges.insert(b, weight))
    }

    fn remove_edge(&mut self, a: NodeId, b: NodeId) -> Option<W> {
        let weight = self.nodes.get_mut(a)?.edges.remove(&b)?;
        self.nodes[b].edges.remove(&a);
        Some(weight)
    }

    fn weight(&self, a: NodeId, b: NodeId) -> Option<&W> {
        self.nodes.get(a)?.edges.get(&b)
    }

    fn neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &W)> {
        self.nodes
            .get(node)
            .into_iter()
            .flat_map(|n| &n.edges)
            .map(|(&to, w)| (to, w))
    }

    fn edges(&self) -> impl Iterator<Item = Edge<&W>> {
        self.nodes.iter().enumerate().flat_map(|(from, n)| {
            // Start at `from` so each undirected edge is yielded once
            n.edges
                .range(from..)
                .map(move |(&to, w)| Edge::new(from, to, w))
        })
    }
}

impl<W: Clone> super::Undirected for UndirectedGraph<W> {}

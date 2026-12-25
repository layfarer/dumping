use std::collections::{BTreeMap, BTreeSet};

use super::{Edge, Graph, NodeId, NodeOutOfRange};

#[derive(Debug, Clone)]
pub struct UNode<W> {
    label: Option<i32>,
    edges: BTreeMap<NodeId, W>, // destination -> weight
}

impl<W> UNode<W> {
    fn new(label: Option<i32>) -> Self {
        Self {
            label,
            edges: BTreeMap::new(),
        }
    }

    #[must_use]
    pub const fn label(&self) -> Option<i32> {
        self.label
    }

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
            nodes: (0..num_nodes).map(|_| UNode::new(None)).collect(),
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

impl<W: Clone> UndirectedGraph<W> {
    #[must_use]
    pub fn neighborhood_subgraph(&self, node: NodeId, closed: bool) -> Option<Self> {
        self.node(node)?;

        let mut keep: BTreeSet<NodeId> = self.neighbors(node).map(|(v, _)| v).collect();
        if closed {
            keep.insert(node);
        }

        let index_map: BTreeMap<NodeId, NodeId> = keep.into_iter().zip(0..).collect();
        let mut sub = Self {
            nodes: index_map
                .keys()
                .map(|&old| UNode::new(self.nodes[old].label()))
                .collect(),
        };

        for (&old_from, &from) in &index_map {
            for (old_to, weight) in self.neighbors(old_from) {
                if old_to >= old_from
                    && let Some(&to) = index_map.get(&old_to)
                {
                    sub.insert_edge(from, to, weight.clone())
                        .expect("new indices are in range");
                }
            }
        }

        Some(sub)
    }
}

impl<W: Clone> super::Undirected for UndirectedGraph<W> {}

// `Clone` is needed because each weight is stored on both endpoints.
impl<W: Clone> Graph for UndirectedGraph<W> {
    type Weight = W;

    fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    fn insert_node(&mut self, label: Option<i32>) -> NodeId {
        self.nodes.push(UNode::new(label));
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

        // self loop
        if a != b {
            self.nodes[b].edges.insert(a, weight.clone());
        }
        Ok(self.nodes[a].edges.insert(b, weight))
    }

    fn remove_edge(&mut self, a: NodeId, b: NodeId) -> Option<W> {
        let removed = self.nodes.get_mut(a)?.edges.remove(&b)?;
        self.nodes[b].edges.remove(&a);
        Some(removed)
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
            n.edges
                .range(from..)
                .map(move |(&to, w)| Edge::new(from, to, w))
        })
    }
}

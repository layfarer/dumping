#![allow(unused)]

use super::edge::Edge;
use std::collections::HashMap;

pub type NodeId = usize;

#[derive(Debug, Clone)]
pub struct Node<W> {
    idx: NodeId,
    edges: HashMap<NodeId, Edge<W>>, // destination index -> Edge
    label: Option<i32>,
}

impl<W> Node<W> {
    #[must_use]
    pub fn new(idx: NodeId, label: Option<i32>) -> Self {
        Self {
            idx,
            edges: HashMap::new(),
            label,
        }
    }

    #[must_use]
    pub const fn idx(&self) -> NodeId {
        self.idx
    }

    #[must_use]
    pub const fn label(&self) -> Option<i32> {
        self.label
    }

    #[must_use]
    pub fn num_edges(&self) -> usize {
        self.edges.len()
    }

    #[must_use]
    pub fn edge(&self, neighbor: NodeId) -> Option<&Edge<W>> {
        self.edges.get(&neighbor)
    }

    pub fn edges(&self) -> impl ExactSizeIterator<Item = &Edge<W>> {
        self.edges.values()
    }

    pub fn insert_edge(&mut self, neighbor: NodeId, weight: W) -> Option<Edge<W>> {
        let new_edge = Edge::new(self.idx, neighbor, weight);
        self.edges.insert(neighbor, new_edge)
    }

    pub fn remove_edge(&mut self, neighbor: NodeId) -> Option<Edge<W>> {
        self.edges.remove(&neighbor)
    }

    #[must_use]
    pub fn sorted_edges(&self) -> Vec<&Edge<W>>
    where
        W: Ord,
    {
        let mut res: Vec<_> = self.edges().collect();
        res.sort_unstable();
        res
    }
}

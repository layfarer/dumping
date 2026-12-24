use std::collections::HashMap;

use super::edge::Edge;

#[derive(Debug, Clone)]
pub struct Node<W> {
    idx: u32,
    edges: HashMap<u32, Edge<W>>, // destination index -> Edge
    label: Option<i32>,
}

impl<W> Node<W> {
    #[must_use]
    pub fn new(idx: u32, label: Option<i32>) -> Self {
        Self {
            idx,
            edges: HashMap::new(),
            label,
        }
    }

    #[must_use]
    pub const fn idx(&self) -> u32 {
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
    pub fn get_edge(&self, neighbor: u32) -> Option<&Edge<W>> {
        self.edges.get(&neighbor)
    }

    pub fn add_edge(&mut self, neighbor: u32, weight: W) -> Option<Edge<W>> {
        let new_edge = Edge::new(self.idx, neighbor, weight);
        self.edges.insert(neighbor, new_edge)
    }

    pub fn remove_edge(&mut self, neighbor: u32) -> Option<Edge<W>> {
        self.edges.remove(&neighbor)
    }

    pub fn get_edge_list(&self) -> impl ExactSizeIterator<Item = &Edge<W>> {
        self.edges.values()
    }

    #[must_use]
    pub fn get_sorted_edge_list(&self) -> Vec<&Edge<W>> 
    where W: Ord,
    {
        let mut res: Vec<_> = self.edges.values().collect();
        res.sort_unstable();
        res
    }
}

use std::collections::VecDeque;

use super::Edge;

pub type NodeId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeOutOfRange(pub NodeId);

impl std::fmt::Display for NodeOutOfRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "node index {} is out of range", self.0)
    }
}

impl std::error::Error for NodeOutOfRange {}

pub trait Graph {
    type Weight;

    fn num_nodes(&self) -> usize;
    fn insert_node(&mut self, label: Option<i32>) -> NodeId;
    fn insert_edge(
        &mut self,
        from: NodeId,
        to: NodeId,
        weight: Self::Weight,
    ) -> Result<Option<Self::Weight>, NodeOutOfRange>;
    fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<Self::Weight>;
    fn weight(&self, from: NodeId, to: NodeId) -> Option<&Self::Weight>;
    fn neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &Self::Weight)>;
    fn edges(&self) -> impl Iterator<Item = Edge<&Self::Weight>>;
    fn contains_edge(&self, from: NodeId, to: NodeId) -> bool {
        self.weight(from, to).is_some()
    }
}

#[must_use]
pub fn bfs<G: Graph>(graph: &G, start: NodeId) -> Vec<NodeId> {
    if start >= graph.num_nodes() {
        return Vec::new();
    }

    let mut visited = vec![false; graph.num_nodes()];
    let mut queue = VecDeque::from([start]);
    let mut order = Vec::new();
    visited[start] = true;

    while let Some(u) = queue.pop_front() {
        order.push(u);
        for (v, _) in graph.neighbors(u) {
            if !std::mem::replace(&mut visited[v], true) {
                queue.push_back(v);
            }
        }
    }

    order
}

pub trait Undirected: Graph {}

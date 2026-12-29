use std::{error::Error, fmt};

use super::Edge;

pub type NodeId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeOutOfRange(pub NodeId);

impl fmt::Display for NodeOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "node index {} is out of range", self.0)
    }
}

impl Error for NodeOutOfRange {}

/// Common interface so algorithms work on any graph representation.
pub trait Graph {
    type Weight;

    fn num_nodes(&self) -> usize;

    /// Adds an isolated node and returns its index.
    fn insert_node(&mut self) -> NodeId;

    /// Inserts or overwrites an edge, returning the previous weight.
    ///
    /// # Errors
    /// Returns [`NodeOutOfRange`] if either node does not exist.
    fn insert_edge(
        &mut self,
        from: NodeId,
        to: NodeId,
        weight: Self::Weight,
    ) -> Result<Option<Self::Weight>, NodeOutOfRange>;

    fn remove_edge(&mut self, from: NodeId, to: NodeId) -> Option<Self::Weight>;

    fn weight(&self, from: NodeId, to: NodeId) -> Option<&Self::Weight>;

    /// Nodes reachable from `node` in one step, ordered by index.
    fn neighbors(&self, node: NodeId) -> impl Iterator<Item = (NodeId, &Self::Weight)>;

    /// Every logical edge exactly once.
    fn edges(&self) -> impl Iterator<Item = Edge<&Self::Weight>>;

    fn contains_edge(&self, from: NodeId, to: NodeId) -> bool {
        self.weight(from, to).is_some()
    }
}

/// Marker for graphs where every edge can be traversed both ways.
pub trait Undirected: Graph {}

/// Marker for graphs whose edges have a direction.
pub trait Directed: Graph {}

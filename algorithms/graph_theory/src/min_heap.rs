use std::cmp::Ordering;

use crate::graph::NodeId;

/// Heap entry ordered so that `BinaryHeap` pops the smallest cost first.
#[derive(Debug)]
pub(crate) struct MinEntry {
    pub(crate) cost: f64,
    pub(crate) node: NodeId,
}

impl Ord for MinEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed operands turn the max-heap into a min-heap
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for MinEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for MinEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for MinEntry {}

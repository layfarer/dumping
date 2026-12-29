use super::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge<W> {
    // Field order matters: compare by weight first, then `from`, then `to`
    pub weight: W,
    from: NodeId,
    to: NodeId,
}

impl<W> Edge<W> {
    #[must_use]
    pub const fn new(from: NodeId, to: NodeId, weight: W) -> Self {
        Self { weight, from, to }
    }

    #[must_use]
    pub const fn from(&self) -> NodeId {
        self.from
    }

    #[must_use]
    pub const fn to(&self) -> NodeId {
        self.to
    }
}

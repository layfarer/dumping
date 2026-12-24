#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge<W> {
    pub weight: W,
    from: u32,
    to: u32,
}

impl<W> Edge<W> {
    #[must_use]
    pub const fn new(from: u32, to: u32, weight: W) -> Self {
        Self { weight, from, to }
    }

    #[must_use]
    pub const fn from(&self) -> u32 {
        self.from
    }

    #[must_use]
    pub const fn to(&self) -> u32 {
        self.to
    }
}

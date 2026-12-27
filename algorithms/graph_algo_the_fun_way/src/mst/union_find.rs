/// Disjoint sets with union by size and path halving.
/// Each operation takes amortized O(α(n)) time, where α is the inverse
/// Ackermann function.
#[derive(Debug, Clone)]
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    num_sets: usize,
}

impl UnionFind {
    #[must_use]
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            num_sets: n,
        }
    }

    #[must_use]
    pub const fn num_sets(&self) -> usize {
        self.num_sets
    }

    /// # Panics
    /// Panic if `x` indexing is out of range.
    /// Complexity: amortized O(α(n)) time.
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    // Merge two sets. Return `false` if they were already joined.
    /// Complexity: amortized O(α(n)) time.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.num_sets -= 1;
        true
    }
}

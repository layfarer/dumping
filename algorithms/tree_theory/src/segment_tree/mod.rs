//! Segment tree với point update trên một monoid bất kỳ.

mod lazy;
mod monoid;

use std::ops::Range;

pub use lazy::LazySegmentTree;
pub use monoid::{Gcd, Max, Min, Monoid, Sum};

use crate::traits::RangeQuery;

/// Segment tree. Node `v` có child `2v` và `2v + 1`.
pub struct SegmentTree<M: Monoid> {
    tree: Vec<M::Value>,
    len: usize,
}

impl<M: Monoid> SegmentTree<M> {
    /// Xây cây từ slice trong `O(n)`.
    pub fn new(data: &[M::Value]) -> Self {
        let mut this = Self {
            tree: vec![M::identity(); 4 * data.len()],
            len: data.len(),
        };
        if !data.is_empty() {
            this.build(1, 0, data.len(), data);
        }
        this
    }

    fn build(&mut self, v: usize, l: usize, r: usize, data: &[M::Value]) {
        if r - l == 1 {
            self.tree[v] = data[l].clone();
            return;
        }
        let m = l + (r - l) / 2;
        self.build(2 * v, l, m, data);
        self.build(2 * v + 1, m, r, data);
        self.pull(v);
    }

    fn pull(&mut self, v: usize) {
        self.tree[v] = M::combine(&self.tree[2 * v], &self.tree[2 * v + 1]);
    }

    /// Gán value mới tại `pos`.
    ///
    /// # Panics
    ///
    /// Panic nếu `pos` vượt quá kích thước.
    pub fn update(&mut self, pos: usize, value: M::Value) {
        assert!(pos < self.len, "pos vượt quá kích thước");
        self.update_node(1, 0, self.len, pos, value);
    }

    fn update_node(&mut self, v: usize, l: usize, r: usize, pos: usize, value: M::Value) {
        if r - l == 1 {
            self.tree[v] = value;
            return;
        }
        let m = l + (r - l) / 2;
        if pos < m {
            self.update_node(2 * v, l, m, pos, value);
        } else {
            self.update_node(2 * v + 1, m, r, pos, value);
        }
        self.pull(v);
    }

    fn query_node(&self, v: usize, l: usize, r: usize, q: &Range<usize>) -> M::Value {
        if q.end <= l || r <= q.start {
            return M::identity();
        }
        if q.start <= l && r <= q.end {
            return self.tree[v].clone();
        }
        let m = l + (r - l) / 2;
        M::combine(
            &self.query_node(2 * v, l, m, q),
            &self.query_node(2 * v + 1, m, r, q),
        )
    }
}

impl<M: Monoid> RangeQuery for SegmentTree<M> {
    type Output = M::Value;

    fn query(&mut self, range: Range<usize>) -> M::Value {
        assert!(
            range.start <= range.end && range.end <= self.len,
            "đoạn không hợp lệ"
        );
        if range.is_empty() {
            return M::identity();
        }
        self.query_node(1, 0, self.len, &range)
    }
}

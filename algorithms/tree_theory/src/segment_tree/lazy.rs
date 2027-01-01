//! Lazy propagation cho range add và range sum.

use std::ops::Range;

use crate::traits::RangeQuery;

/// Segment tree hỗ trợ cộng một số vào cả đoạn.
pub struct LazySegmentTree {
    sum: Vec<i64>,
    lazy: Vec<i64>,
    len: usize,
}

impl LazySegmentTree {
    /// Xây cây từ slice.
    pub fn new(data: &[i64]) -> Self {
        let mut this = Self {
            sum: vec![0; 4 * data.len()],
            lazy: vec![0; 4 * data.len()],
            len: data.len(),
        };
        if !data.is_empty() {
            this.build(1, 0, data.len(), data);
        }
        this
    }

    fn build(&mut self, v: usize, l: usize, r: usize, data: &[i64]) {
        if r - l == 1 {
            self.sum[v] = data[l];
            return;
        }
        let m = l + (r - l) / 2;
        self.build(2 * v, l, m, data);
        self.build(2 * v + 1, m, r, data);
        self.sum[v] = self.sum[2 * v] + self.sum[2 * v + 1];
    }

    fn apply(&mut self, v: usize, length: usize, delta: i64) {
        self.sum[v] += delta * length as i64;
        self.lazy[v] += delta;
    }

    fn push(&mut self, v: usize, l: usize, r: usize) {
        if self.lazy[v] != 0 {
            let m = l + (r - l) / 2;
            self.apply(2 * v, m - l, self.lazy[v]);
            self.apply(2 * v + 1, r - m, self.lazy[v]);
            self.lazy[v] = 0;
        }
    }

    fn check(&self, range: &Range<usize>) {
        assert!(
            range.start <= range.end && range.end <= self.len,
            "đoạn không hợp lệ"
        );
    }

    /// Cộng `delta` vào mọi phần tử trong đoạn.
    ///
    /// # Panics
    ///
    /// Panic nếu đoạn không hợp lệ.
    pub fn range_add(&mut self, range: Range<usize>, delta: i64) {
        self.check(&range);
        if !range.is_empty() {
            self.add_node(1, 0, self.len, &range, delta);
        }
    }

    fn add_node(&mut self, v: usize, l: usize, r: usize, q: &Range<usize>, delta: i64) {
        if q.end <= l || r <= q.start {
            return;
        }
        if q.start <= l && r <= q.end {
            self.apply(v, r - l, delta);
            return;
        }
        self.push(v, l, r);
        let m = l + (r - l) / 2;
        self.add_node(2 * v, l, m, q, delta);
        self.add_node(2 * v + 1, m, r, q, delta);
        self.sum[v] = self.sum[2 * v] + self.sum[2 * v + 1];
    }

    fn query_node(&mut self, v: usize, l: usize, r: usize, q: &Range<usize>) -> i64 {
        if q.end <= l || r <= q.start {
            return 0;
        }
        if q.start <= l && r <= q.end {
            return self.sum[v];
        }
        self.push(v, l, r);
        let m = l + (r - l) / 2;
        self.query_node(2 * v, l, m, q) + self.query_node(2 * v + 1, m, r, q)
    }
}

impl RangeQuery for LazySegmentTree {
    type Output = i64;

    fn query(&mut self, range: Range<usize>) -> i64 {
        self.check(&range);
        if range.is_empty() {
            return 0;
        }
        self.query_node(1, 0, self.len, &range)
    }
}

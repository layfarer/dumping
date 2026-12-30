use super::{node::Node, BPlusTree};

/// Iterator trên đoạn key `[lo, hi]`, đi ngang qua các leaf.
pub struct Range<'a, K, V> {
    tree: &'a BPlusTree<K, V>,
    leaf: Option<usize>,
    pos: usize,
    hi: K,
}

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    /// Mọi entry có key trong đoạn đóng `[lo, hi]`.
    pub fn range(&self, lo: &K, hi: &K) -> Range<'_, K, V> {
        let leaf = self.find_leaf(lo);
        let pos = self.arena[leaf].keys().partition_point(|k| k < lo);
        Range {
            tree: self,
            leaf: Some(leaf),
            pos,
            hi: hi.clone(),
        }
    }
}

impl<'a, K: Ord, V> Iterator for Range<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let Node::Leaf { keys, values, next } = &self.tree.arena[self.leaf?] else {
                unreachable!("chỉ duyệt trên leaf")
            };
            if self.pos == keys.len() {
                self.leaf = *next;
                self.pos = 0;
                continue;
            }
            let i = self.pos;
            if keys[i] > self.hi {
                self.leaf = None;
                return None;
            }
            self.pos += 1;
            return Some((&keys[i], &values[i]));
        }
    }
}

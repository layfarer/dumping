//! B-tree theo minimum degree `t` (CLRS). Node được lưu trong arena.

mod delete;
mod insert;
mod node;

use node::Node;

use crate::traits::TreeMap;

const DEFAULT_DEGREE: usize = 6;

/// B-tree.
pub struct BTree<K, V> {
    arena: Vec<Node<K, V>>,
    free: Vec<usize>,
    root: usize,
    t: usize,
    len: usize,
}

impl<K: Ord, V> BTree<K, V> {
    /// Tạo B-tree với degree mặc định.
    pub fn new() -> Self {
        Self::with_degree(DEFAULT_DEGREE)
    }

    /// Tạo B-tree với minimum degree `t`.
    ///
    /// # Panics
    ///
    /// Panic nếu `t < 2`.
    pub fn with_degree(t: usize) -> Self {
        assert!(t >= 2, "minimum degree phải ít nhất là 2");
        Self {
            arena: vec![Node::default()],
            free: Vec::new(),
            root: 0,
            t,
            len: 0,
        }
    }

    /// Mọi cặp key và value theo thứ tự tăng dần.
    pub fn entries(&self) -> Vec<(&K, &V)> {
        let mut out = Vec::with_capacity(self.len);
        self.collect(self.root, &mut out);
        out
    }

    fn collect<'a>(&'a self, id: usize, out: &mut Vec<(&'a K, &'a V)>) {
        let node = &self.arena[id];
        for i in 0..node.keys.len() {
            if !node.is_leaf() {
                self.collect(node.children[i], out);
            }
            out.push((&node.keys[i], &node.values[i]));
        }
        if let Some(&last) = node.children.last() {
            self.collect(last, out);
        }
    }

    fn alloc(&mut self, node: Node<K, V>) -> usize {
        match self.free.pop() {
            Some(id) => {
                self.arena[id] = node;
                id
            }
            None => {
                self.arena.push(node);
                self.arena.len() - 1
            }
        }
    }

    /// Kiểm tra invariant. Dùng trong test.
    ///
    /// # Panics
    ///
    /// Panic nếu cây vi phạm invariant.
    #[doc(hidden)]
    pub fn check_invariants(&self) {
        self.check_node(self.root);
        let entries = self.entries();
        assert_eq!(entries.len(), self.len);
        assert!(entries.windows(2).all(|w| w[0].0 < w[1].0));
    }

    /// Trả về height của subtree.
    fn check_node(&self, id: usize) -> usize {
        let node = &self.arena[id];
        assert!(node.keys.len() < 2 * self.t);
        assert!(id == self.root || node.keys.len() >= self.t - 1);
        assert_eq!(node.keys.len(), node.values.len());
        if node.is_leaf() {
            return 1;
        }
        assert_eq!(node.children.len(), node.keys.len() + 1);
        let heights: Vec<usize> = node.children.iter().map(|&c| self.check_node(c)).collect();
        assert!(heights.windows(2).all(|w| w[0] == w[1]));
        heights[0] + 1
    }
}

impl<K: Ord, V> TreeMap<K, V> for BTree<K, V> {
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_entry(key, value)
    }

    fn get(&self, key: &K) -> Option<&V> {
        let mut node = &self.arena[self.root];
        loop {
            match node.keys.binary_search(key) {
                Ok(i) => return Some(&node.values[i]),
                Err(_) if node.is_leaf() => return None,
                Err(i) => node = &self.arena[node.children[i]],
            }
        }
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        self.remove_entry(key)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<K: Ord, V> Default for BTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

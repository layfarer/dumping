//! B+ tree: data nằm ở leaf, các leaf liên kết với nhau.

mod delete;
mod insert;
mod node;
mod range;

use node::Node;
pub use range::Range;

use crate::traits::TreeMap;

const DEFAULT_ORDER: usize = 16;

/// B+ tree.
pub struct BPlusTree<K, V> {
    arena: Vec<Node<K, V>>,
    free: Vec<usize>,
    root: usize,
    /// Số key tối đa trong một node.
    order: usize,
    len: usize,
}

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    /// Tạo B+ tree với order mặc định.
    pub fn new() -> Self {
        Self::with_order(DEFAULT_ORDER)
    }

    /// Tạo B+ tree với số key tối đa mỗi node là `order`.
    ///
    /// # Panics
    ///
    /// Panic nếu `order < 3`.
    pub fn with_order(order: usize) -> Self {
        assert!(order >= 3, "order phải ít nhất là 3");
        Self {
            arena: vec![Node::default()],
            free: Vec::new(),
            root: 0,
            order,
            len: 0,
        }
    }

    fn min_leaf(&self) -> usize {
        self.order.div_ceil(2)
    }

    fn min_internal(&self) -> usize {
        self.order / 2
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

    /// Đi từ root xuống leaf có thể chứa `key`.
    fn find_leaf(&self, key: &K) -> usize {
        let mut id = self.root;
        while let Node::Internal { keys, children } = &self.arena[id] {
            id = children[keys.partition_point(|k| k <= key)];
        }
        id
    }

    /// Kiểm tra invariant. Dùng trong test.
    ///
    /// # Panics
    ///
    /// Panic nếu cây vi phạm invariant.
    #[doc(hidden)]
    pub fn check_invariants(&self) {
        let mut leaves = Vec::new();
        self.check_node(self.root, None, None, &mut leaves);
        let mut total = 0;
        for (i, &id) in leaves.iter().enumerate() {
            let Node::Leaf { keys, next, .. } = &self.arena[id] else {
                unreachable!()
            };
            total += keys.len();
            assert_eq!(*next, leaves.get(i + 1).copied());
        }
        assert_eq!(total, self.len);
    }

    fn check_node(
        &self,
        id: usize,
        lo: Option<&K>,
        hi: Option<&K>,
        leaves: &mut Vec<usize>,
    ) -> usize {
        let node = &self.arena[id];
        let keys = node.keys();
        assert!(keys.len() <= self.order);
        assert!(keys.windows(2).all(|w| w[0] < w[1]));
        assert!(keys
            .iter()
            .all(|k| lo.is_none_or(|lo| k >= lo) && hi.is_none_or(|hi| k < hi)));
        match node {
            Node::Leaf { values, .. } => {
                assert_eq!(keys.len(), values.len());
                assert!(id == self.root || keys.len() >= self.min_leaf());
                leaves.push(id);
                1
            }
            Node::Internal { children, .. } => {
                assert!(id == self.root || keys.len() >= self.min_internal());
                assert_eq!(children.len(), keys.len() + 1);
                let mut heights = Vec::new();
                for (i, &child) in children.iter().enumerate() {
                    let lo = if i == 0 { lo } else { Some(&keys[i - 1]) };
                    let hi = keys.get(i).or(hi);
                    heights.push(self.check_node(child, lo, hi, leaves));
                }
                assert!(heights.windows(2).all(|w| w[0] == w[1]));
                heights[0] + 1
            }
        }
    }
}

impl<K: Ord + Clone, V> TreeMap<K, V> for BPlusTree<K, V> {
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_entry(key, value)
    }

    fn get(&self, key: &K) -> Option<&V> {
        match &self.arena[self.find_leaf(key)] {
            Node::Leaf { keys, values, .. } => keys.binary_search(key).ok().map(|i| &values[i]),
            Node::Internal { .. } => unreachable!("find_leaf luôn trả về leaf"),
        }
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        self.remove_entry(key)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<K: Ord + Clone, V> Default for BPlusTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

//! Red-Black tree theo CLRS, node nằm trong arena.
//!
//! Index `0` của mảng child là left, `1` là right. Nhờ đó các trường hợp
//! đối xứng dùng chung một đoạn code.

mod delete;
mod insert;

use std::cmp::Ordering;

use crate::traits::TreeMap;

/// Thay cho con trỏ rỗng. NIL luôn được xem là black.
const NIL: usize = usize::MAX;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Black,
}

struct Node<K, V> {
    key: K,
    value: V,
    color: Color,
    parent: usize,
    child: [usize; 2],
}

/// Red-Black tree.
pub struct RedBlackTree<K, V> {
    arena: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    root: usize,
    len: usize,
}

impl<K: Ord, V> RedBlackTree<K, V> {
    /// Tạo cây rỗng.
    pub fn new() -> Self {
        Self {
            arena: Vec::new(),
            free: Vec::new(),
            root: NIL,
            len: 0,
        }
    }

    fn node(&self, id: usize) -> &Node<K, V> {
        self.arena[id].as_ref().expect("node còn sống")
    }

    fn node_mut(&mut self, id: usize) -> &mut Node<K, V> {
        self.arena[id].as_mut().expect("node còn sống")
    }

    fn is_red(&self, id: usize) -> bool {
        id != NIL && self.node(id).color == Color::Red
    }

    fn set_color(&mut self, id: usize, color: Color) {
        if id != NIL {
            self.node_mut(id).color = color;
        }
    }

    /// `id` là child phía nào của `parent`. `id` được phép là NIL.
    fn side(&self, parent: usize, id: usize) -> usize {
        usize::from(self.node(parent).child[0] != id)
    }

    fn find(&self, key: &K) -> usize {
        let mut id = self.root;
        while id != NIL {
            let node = self.node(id);
            match key.cmp(&node.key) {
                Ordering::Less => id = node.child[0],
                Ordering::Greater => id = node.child[1],
                Ordering::Equal => break,
            }
        }
        id
    }

    /// Đặt subtree `v` vào vị trí của node `u`.
    fn transplant(&mut self, u: usize, v: usize) {
        let parent = self.node(u).parent;
        if parent == NIL {
            self.root = v;
        } else {
            let side = self.side(parent, u);
            self.node_mut(parent).child[side] = v;
        }
        if v != NIL {
            self.node_mut(v).parent = parent;
        }
    }

    /// Rotate `x` đi xuống phía `dir`. `dir = 0` là left rotation.
    fn rotate(&mut self, x: usize, dir: usize) {
        let y = self.node(x).child[1 - dir];
        let middle = self.node(y).child[dir];
        self.node_mut(x).child[1 - dir] = middle;
        if middle != NIL {
            self.node_mut(middle).parent = x;
        }
        self.transplant(x, y);
        self.node_mut(y).child[dir] = x;
        self.node_mut(x).parent = y;
    }

    /// Mọi cặp key và value theo thứ tự tăng dần.
    pub fn entries(&self) -> Vec<(&K, &V)> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = Vec::new();
        let mut cur = self.root;
        loop {
            while cur != NIL {
                stack.push(cur);
                cur = self.node(cur).child[0];
            }
            let Some(id) = stack.pop() else {
                return out;
            };
            let node = self.node(id);
            out.push((&node.key, &node.value));
            cur = node.child[1];
        }
    }

    /// Số node trên path dài nhất từ root xuống leaf.
    pub fn height(&self) -> usize {
        self.height_of(self.root)
    }

    // Recursion an toàn vì height là O(log n).
    fn height_of(&self, id: usize) -> usize {
        if id == NIL {
            return 0;
        }
        let [l, r] = self.node(id).child;
        1 + self.height_of(l).max(self.height_of(r))
    }

    /// Kiểm tra invariant. Dùng trong test.
    ///
    /// # Panics
    ///
    /// Panic nếu cây vi phạm invariant.
    #[doc(hidden)]
    pub fn check_invariants(&self) {
        assert!(!self.is_red(self.root), "root phải black");
        assert!(self.root == NIL || self.node(self.root).parent == NIL);
        self.check_node(self.root);
        let entries = self.entries();
        assert_eq!(entries.len(), self.len);
        assert!(entries.windows(2).all(|w| w[0].0 < w[1].0));
    }

    /// Trả về black height.
    fn check_node(&self, id: usize) -> usize {
        if id == NIL {
            return 1;
        }
        let node = self.node(id);
        for child in node.child {
            if child != NIL {
                assert_eq!(self.node(child).parent, id);
                assert!(
                    !(self.is_red(id) && self.is_red(child)),
                    "hai red liên tiếp"
                );
            }
        }
        let left = self.check_node(node.child[0]);
        assert_eq!(left, self.check_node(node.child[1]), "black height lệch");
        left + usize::from(node.color == Color::Black)
    }
}

impl<K: Ord, V> TreeMap<K, V> for RedBlackTree<K, V> {
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_entry(key, value)
    }

    fn get(&self, key: &K) -> Option<&V> {
        let id = self.find(key);
        (id != NIL).then(|| &self.node(id).value)
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        self.remove_entry(key)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<K: Ord, V> Default for RedBlackTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

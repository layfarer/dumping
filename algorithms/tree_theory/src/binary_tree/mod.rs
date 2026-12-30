//! Binary tree tổng quát, không có thứ tự giữa các value.
//!
//! Node nằm trong arena, mọi operation đều iterative.

mod traversal;

/// Định danh của node trong một cây.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(usize);

/// Phía của child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Left child.
    Left,
    /// Right child.
    Right,
}

struct Node<T> {
    value: T,
    parent: Option<usize>,
    children: [Option<usize>; 2],
}

/// Binary tree. `NodeId` chỉ hợp lệ với cây đã tạo ra nó.
pub struct BinaryTree<T> {
    arena: Vec<Node<T>>,
}

impl<T> BinaryTree<T> {
    /// Tạo cây rỗng.
    pub fn new() -> Self {
        Self { arena: Vec::new() }
    }

    /// Xây cây từ danh sách level order kiểu LeetCode, `None` là vị trí trống.
    pub fn from_level_order(values: impl IntoIterator<Item = Option<T>>) -> Self {
        let mut values = values.into_iter();
        let mut tree = Self::new();
        let Some(Some(root)) = values.next() else {
            return tree;
        };
        tree.push(root, None);
        let mut parent = 0;
        // Arena được điền theo level order nên index chính là thứ tự BFS.
        while parent < tree.arena.len() {
            for side in [Side::Left, Side::Right] {
                match values.next() {
                    Some(Some(value)) => {
                        tree.add_child(NodeId(parent), side, value);
                    }
                    Some(None) => {}
                    None => return tree,
                }
            }
            parent += 1;
        }
        tree
    }

    fn push(&mut self, value: T, parent: Option<usize>) -> usize {
        self.arena.push(Node {
            value,
            parent,
            children: [None, None],
        });
        self.arena.len() - 1
    }

    /// Tạo root. Trả về `None` nếu cây đã có root.
    pub fn set_root(&mut self, value: T) -> Option<NodeId> {
        self.is_empty().then(|| NodeId(self.push(value, None)))
    }

    /// Thêm child. Trả về `None` nếu vị trí đã có node.
    ///
    /// # Panics
    ///
    /// Panic nếu `parent` không thuộc cây.
    pub fn add_child(&mut self, parent: NodeId, side: Side, value: T) -> Option<NodeId> {
        if self.arena[parent.0].children[side as usize].is_some() {
            return None;
        }
        let id = self.push(value, Some(parent.0));
        self.arena[parent.0].children[side as usize] = Some(id);
        Some(NodeId(id))
    }

    /// Root của cây.
    pub fn root(&self) -> Option<NodeId> {
        (!self.is_empty()).then_some(NodeId(0))
    }

    /// Child ở phía `side`.
    pub fn child(&self, id: NodeId, side: Side) -> Option<NodeId> {
        self.arena[id.0].children[side as usize].map(NodeId)
    }

    /// Value của node.
    pub fn value(&self, id: NodeId) -> &T {
        &self.arena[id.0].value
    }

    /// Số node.
    pub fn len(&self) -> usize {
        self.arena.len()
    }

    /// Kiểm tra cây rỗng.
    pub fn is_empty(&self) -> bool {
        self.arena.is_empty()
    }

    /// Height tính theo số node của mọi subtree.
    fn heights(&self) -> Vec<usize> {
        let mut heights = vec![0; self.len()];
        // Child luôn được tạo sau parent, nên duyệt ngược là bottom-up.
        for id in (0..self.len()).rev() {
            let [l, r] = self.child_heights(&heights, id);
            heights[id] = 1 + l.max(r);
        }
        heights
    }

    fn child_heights(&self, heights: &[usize], id: usize) -> [usize; 2] {
        self.arena[id].children.map(|c| c.map_or(0, |c| heights[c]))
    }

    /// Số node trên path dài nhất từ root xuống leaf.
    pub fn height(&self) -> usize {
        self.heights().first().copied().unwrap_or(0)
    }

    /// Số edge trên path dài nhất giữa hai node bất kỳ.
    pub fn diameter(&self) -> usize {
        let heights = self.heights();
        (0..self.len())
            .map(|id| self.child_heights(&heights, id).iter().sum())
            .max()
            .unwrap_or(0)
    }

    /// Mọi node có height hai subtree lệch nhau không quá 1.
    pub fn is_balanced(&self) -> bool {
        let heights = self.heights();
        (0..self.len()).all(|id| {
            let [l, r] = self.child_heights(&heights, id);
            l.abs_diff(r) <= 1
        })
    }

    /// Đổi chỗ left và right ở mọi node.
    pub fn invert(&mut self) {
        self.arena.iter_mut().for_each(|n| n.children.swap(0, 1));
    }

    fn depth(&self, mut id: usize) -> usize {
        let mut depth = 0;
        while let Some(parent) = self.arena[id].parent {
            id = parent;
            depth += 1;
        }
        depth
    }

    /// Lowest Common Ancestor của hai node, `O(h)`.
    pub fn lca(&self, a: NodeId, b: NodeId) -> NodeId {
        let (mut a, mut b) = (a.0, b.0);
        let (mut da, mut db) = (self.depth(a), self.depth(b));
        let up = |id: usize| {
            self.arena[id]
                .parent
                .expect("depth lớn hơn 0 thì có parent")
        };
        while da > db {
            a = up(a);
            da -= 1;
        }
        while db > da {
            b = up(b);
            db -= 1;
        }
        while a != b {
            a = up(a);
            b = up(b);
        }
        NodeId(a)
    }
}

impl<T> Default for BinaryTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

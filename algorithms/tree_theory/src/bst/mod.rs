//! Binary Search Tree không tự cân bằng.
//!
//! Mọi operation đều iterative, nên cây suy biến không làm tràn stack.

use std::cmp::Ordering;

use crate::traits::TreeMap;

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    value: V,
    left: Link<K, V>,
    right: Link<K, V>,
}

/// Binary Search Tree.
pub struct Bst<K, V> {
    root: Link<K, V>,
    len: usize,
}

impl<K: Ord, V> Bst<K, V> {
    /// Tạo cây rỗng.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    /// Duyệt inorder, tức là theo key tăng dần.
    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left(&self.root);
        iter
    }

    /// Số node trên đường dài nhất. Cây rỗng có height bằng 0.
    pub fn height(&self) -> usize {
        let mut level: Vec<&Node<K, V>> = self.root.as_deref().into_iter().collect();
        let mut height = 0;
        while !level.is_empty() {
            height += 1;
            level = level
                .iter()
                .flat_map(|n| [n.left.as_deref(), n.right.as_deref()])
                .flatten()
                .collect();
        }
        height
    }
}

/// Tách node nhỏ nhất ra khỏi subtree.
fn pop_min<K, V>(mut link: &mut Link<K, V>) -> Link<K, V> {
    while link.as_ref()?.left.is_some() {
        link = &mut link.as_mut()?.left;
    }
    let mut node = link.take()?;
    *link = node.right.take();
    Some(node)
}

impl<K: Ord, V> TreeMap<K, V> for Bst<K, V> {
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        let mut link = &mut self.root;
        while let Some(node) = link {
            match key.cmp(&node.key) {
                Ordering::Less => link = &mut node.left,
                Ordering::Greater => link = &mut node.right,
                Ordering::Equal => return Some(std::mem::replace(&mut node.value, value)),
            }
        }
        *link = Some(Box::new(Node {
            key,
            value,
            left: None,
            right: None,
        }));
        self.len += 1;
        None
    }

    fn get(&self, key: &K) -> Option<&V> {
        let mut cur = self.root.as_deref();
        while let Some(node) = cur {
            match key.cmp(&node.key) {
                Ordering::Less => cur = node.left.as_deref(),
                Ordering::Greater => cur = node.right.as_deref(),
                Ordering::Equal => return Some(&node.value),
            }
        }
        None
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        let mut link = &mut self.root;
        loop {
            match key.cmp(&link.as_ref()?.key) {
                Ordering::Less => link = &mut link.as_mut()?.left,
                Ordering::Greater => link = &mut link.as_mut()?.right,
                Ordering::Equal => break,
            }
        }
        let mut node = link.take()?;
        match (node.left.take(), node.right.take()) {
            (None, child) | (child, None) => *link = child,
            (left, mut right) => {
                // Successor thay vào vị trí của node bị xóa.
                let mut successor = pop_min(&mut right)?;
                successor.left = left;
                successor.right = right;
                *link = Some(successor);
            }
        }
        self.len -= 1;
        Some(node.value)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<K: Ord, V> Default for Bst<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> Drop for Bst<K, V> {
    // Drop mặc định là recursive, có thể tràn stack với cây suy biến.
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<K, V>>> = self.root.take().into_iter().collect();
        while let Some(mut node) = stack.pop() {
            stack.extend(node.left.take());
            stack.extend(node.right.take());
        }
    }
}

/// Iterator inorder.
pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn push_left(&mut self, mut link: &'a Link<K, V>) {
        while let Some(node) = link {
            self.stack.push(node);
            link = &node.left;
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left(&node.right);
        Some((&node.key, &node.value))
    }
}

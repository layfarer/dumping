//! Delete một lượt: mọi child được đi xuống đều có ít nhất `t` key.

use std::mem;

use super::BTree;

impl<K: Ord, V> BTree<K, V> {
    pub(super) fn remove_entry(&mut self, key: &K) -> Option<V> {
        let removed = self.remove_from(self.root, key);
        let root = &self.arena[self.root];
        if root.keys.is_empty() && !root.is_leaf() {
            // Root hết key: height giảm.
            let old = self.root;
            self.root = self.arena[old].children[0];
            self.arena[old] = Default::default();
            self.free.push(old);
        }
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    fn remove_from(&mut self, id: usize, key: &K) -> Option<V> {
        match self.arena[id].keys.binary_search(key) {
            Ok(i) if self.arena[id].is_leaf() => {
                self.arena[id].keys.remove(i);
                Some(self.arena[id].values.remove(i))
            }
            Ok(i) => {
                let left = self.arena[id].children[i];
                let right = self.arena[id].children[i + 1];
                let replacement = if self.arena[left].keys.len() >= self.t {
                    Some(self.pop_max(left)) // Predecessor.
                } else if self.arena[right].keys.len() >= self.t {
                    Some(self.pop_min(right)) // Successor.
                } else {
                    None
                };
                match replacement {
                    Some((k, v)) => {
                        self.arena[id].keys[i] = k;
                        Some(mem::replace(&mut self.arena[id].values[i], v))
                    }
                    None => {
                        self.merge(id, i);
                        self.remove_from(left, key)
                    }
                }
            }
            Err(_) if self.arena[id].is_leaf() => None,
            Err(i) => {
                let i = self.fill(id, i);
                let child = self.arena[id].children[i];
                self.remove_from(child, key)
            }
        }
    }

    fn pop_max(&mut self, mut id: usize) -> (K, V) {
        while !self.arena[id].is_leaf() {
            let last = self.arena[id].children.len() - 1;
            let i = self.fill(id, last);
            id = self.arena[id].children[i];
        }
        let node = &mut self.arena[id];
        let last = node.keys.len() - 1;
        (node.keys.remove(last), node.values.remove(last))
    }

    fn pop_min(&mut self, mut id: usize) -> (K, V) {
        while !self.arena[id].is_leaf() {
            let i = self.fill(id, 0);
            id = self.arena[id].children[i];
        }
        let node = &mut self.arena[id];
        (node.keys.remove(0), node.values.remove(0))
    }

    /// Bảo đảm child thứ `i` có ít nhất `t` key. Trả về index mới của child.
    fn fill(&mut self, parent: usize, i: usize) -> usize {
        let children = &self.arena[parent].children;
        let has_spare = |j: usize| self.arena[children[j]].keys.len() >= self.t;
        let has_right = i + 1 < children.len();
        if has_spare(i) {
            i
        } else if i > 0 && has_spare(i - 1) {
            self.borrow_from_left(parent, i);
            i
        } else if has_right && has_spare(i + 1) {
            self.borrow_from_right(parent, i);
            i
        } else if has_right {
            self.merge(parent, i);
            i
        } else {
            self.merge(parent, i - 1);
            i - 1
        }
    }

    fn borrow_from_left(&mut self, parent: usize, i: usize) {
        let left = self.arena[parent].children[i - 1];
        let child = self.arena[parent].children[i];
        let node = &mut self.arena[left];
        let last = node.keys.len() - 1;
        let (k, v) = (node.keys.remove(last), node.values.remove(last));
        let grandchild = node.children.pop();

        let sep_key = mem::replace(&mut self.arena[parent].keys[i - 1], k);
        let sep_value = mem::replace(&mut self.arena[parent].values[i - 1], v);

        let node = &mut self.arena[child];
        node.keys.insert(0, sep_key);
        node.values.insert(0, sep_value);
        if let Some(g) = grandchild {
            node.children.insert(0, g);
        }
    }

    fn borrow_from_right(&mut self, parent: usize, i: usize) {
        let child = self.arena[parent].children[i];
        let right = self.arena[parent].children[i + 1];
        let node = &mut self.arena[right];
        let (k, v) = (node.keys.remove(0), node.values.remove(0));
        let grandchild = (!node.is_leaf()).then(|| node.children.remove(0));

        let sep_key = mem::replace(&mut self.arena[parent].keys[i], k);
        let sep_value = mem::replace(&mut self.arena[parent].values[i], v);

        let node = &mut self.arena[child];
        node.keys.push(sep_key);
        node.values.push(sep_value);
        node.children.extend(grandchild);
    }

    /// Gộp child `i`, separator `i` và child `i + 1`.
    fn merge(&mut self, parent: usize, i: usize) {
        let node = &mut self.arena[parent];
        let sep_key = node.keys.remove(i);
        let sep_value = node.values.remove(i);
        let left = node.children[i];
        let right = node.children.remove(i + 1);

        let mut sibling = mem::take(&mut self.arena[right]);
        self.free.push(right);
        let node = &mut self.arena[left];
        node.keys.push(sep_key);
        node.values.push(sep_value);
        node.keys.append(&mut sibling.keys);
        node.values.append(&mut sibling.values);
        node.children.append(&mut sibling.children);
    }
}

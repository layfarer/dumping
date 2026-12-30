use std::mem;

use super::{node::Node, BPlusTree};

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    pub(super) fn remove_entry(&mut self, key: &K) -> Option<V> {
        let removed = self.remove_from(self.root, key)?;
        if let Node::Internal { keys, children } = &self.arena[self.root] {
            if keys.is_empty() {
                let old = self.root;
                self.root = children[0];
                self.release(old);
            }
        }
        self.len -= 1;
        Some(removed)
    }

    fn release(&mut self, id: usize) {
        self.arena[id] = Node::default();
        self.free.push(id);
    }

    fn remove_from(&mut self, id: usize, key: &K) -> Option<V> {
        match &mut self.arena[id] {
            Node::Leaf { keys, values, .. } => {
                let i = keys.binary_search(key).ok()?;
                keys.remove(i);
                Some(values.remove(i))
            }
            Node::Internal { keys, children } => {
                let i = keys.partition_point(|k| k <= key);
                let child = children[i];
                let removed = self.remove_from(child, key)?;
                if self.is_underflow(child) {
                    self.rebalance(id, i);
                }
                Some(removed)
            }
        }
    }

    fn is_underflow(&self, id: usize) -> bool {
        self.arena[id].keys().len() < self.minimum(id)
    }

    fn minimum(&self, id: usize) -> usize {
        match self.arena[id] {
            Node::Leaf { .. } => self.min_leaf(),
            Node::Internal { .. } => self.min_internal(),
        }
    }

    fn has_spare(&self, id: usize) -> bool {
        self.arena[id].keys().len() > self.minimum(id)
    }

    /// Sửa underflow của child thứ `i`: borrow trước, merge sau.
    fn rebalance(&mut self, parent: usize, i: usize) {
        let Node::Internal { children, .. } = &self.arena[parent] else {
            unreachable!()
        };
        let left = (i > 0).then(|| children[i - 1]);
        let right = children.get(i + 1).copied();

        if left.is_some_and(|id| self.has_spare(id)) {
            self.borrow(parent, i - 1, true);
        } else if right.is_some_and(|id| self.has_spare(id)) {
            self.borrow(parent, i, false);
        } else {
            self.merge(parent, if i > 0 { i - 1 } else { i });
        }
    }

    /// Chuyển một phần tử giữa child `s` và child `s + 1`.
    fn borrow(&mut self, parent: usize, s: usize, from_left: bool) {
        let Node::Internal { keys, children } = &mut self.arena[parent] else {
            unreachable!()
        };
        let (left_id, right_id) = (children[s], children[s + 1]);
        let mut separator = keys[s].clone();
        let mut left = mem::take(&mut self.arena[left_id]);
        let mut right = mem::take(&mut self.arena[right_id]);

        match (&mut left, &mut right) {
            (
                Node::Leaf {
                    keys: lk,
                    values: lv,
                    ..
                },
                Node::Leaf {
                    keys: rk,
                    values: rv,
                    ..
                },
            ) => {
                if from_left {
                    rk.insert(0, lk.pop().expect("sibling dư key"));
                    rv.insert(0, lv.pop().expect("sibling dư value"));
                } else {
                    lk.push(rk.remove(0));
                    lv.push(rv.remove(0));
                }
                separator = rk[0].clone();
            }
            (
                Node::Internal {
                    keys: lk,
                    children: lc,
                },
                Node::Internal {
                    keys: rk,
                    children: rc,
                },
            ) => {
                // Key được rotate qua parent.
                if from_left {
                    let up = lk.pop().expect("sibling dư key");
                    rk.insert(0, mem::replace(&mut separator, up));
                    rc.insert(0, lc.pop().expect("sibling dư child"));
                } else {
                    let up = rk.remove(0);
                    lk.push(mem::replace(&mut separator, up));
                    lc.push(rc.remove(0));
                }
            }
            _ => unreachable!("sibling luôn cùng loại"),
        }

        self.arena[left_id] = left;
        self.arena[right_id] = right;
        if let Node::Internal { keys, .. } = &mut self.arena[parent] {
            keys[s] = separator;
        }
    }

    /// Gộp child `s + 1` vào child `s`.
    fn merge(&mut self, parent: usize, s: usize) {
        let Node::Internal { keys, children } = &mut self.arena[parent] else {
            unreachable!()
        };
        let separator = keys.remove(s);
        let left_id = children[s];
        let right_id = children.remove(s + 1);
        let right = mem::take(&mut self.arena[right_id]);
        self.free.push(right_id);

        match (&mut self.arena[left_id], right) {
            (
                Node::Leaf { keys, values, next },
                Node::Leaf {
                    keys: mut rk,
                    values: mut rv,
                    next: rn,
                },
            ) => {
                keys.append(&mut rk);
                values.append(&mut rv);
                *next = rn;
            }
            (
                Node::Internal { keys, children },
                Node::Internal {
                    keys: mut rk,
                    children: mut rc,
                },
            ) => {
                keys.push(separator);
                keys.append(&mut rk);
                children.append(&mut rc);
            }
            _ => unreachable!("sibling luôn cùng loại"),
        }
    }
}

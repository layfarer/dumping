use std::mem;

use super::{node::Node, BTree};

impl<K: Ord, V> BTree<K, V> {
    /// Insert một lượt từ trên xuống với preemptive split.
    pub(super) fn insert_entry(&mut self, key: K, value: V) -> Option<V> {
        if self.arena[self.root].keys.len() == 2 * self.t - 1 {
            // Root full: tạo root mới. Đây là lúc height tăng.
            let new_root = self.alloc(Node {
                children: vec![self.root],
                ..Node::default()
            });
            self.root = new_root;
            self.split_child(new_root, 0);
        }

        let mut id = self.root;
        loop {
            let mut i = match self.arena[id].keys.binary_search(&key) {
                Ok(i) => return Some(mem::replace(&mut self.arena[id].values[i], value)),
                Err(i) => i,
            };
            if self.arena[id].is_leaf() {
                self.arena[id].keys.insert(i, key);
                self.arena[id].values.insert(i, value);
                self.len += 1;
                return None;
            }
            let child = self.arena[id].children[i];
            if self.arena[child].keys.len() == 2 * self.t - 1 {
                self.split_child(id, i);
                // Median vừa đi lên, cần so sánh lại.
                match key.cmp(&self.arena[id].keys[i]) {
                    std::cmp::Ordering::Equal => {
                        return Some(mem::replace(&mut self.arena[id].values[i], value));
                    }
                    std::cmp::Ordering::Greater => i += 1,
                    std::cmp::Ordering::Less => {}
                }
            }
            id = self.arena[id].children[i];
        }
    }

    /// Split child thứ `i` đang full thành hai node.
    fn split_child(&mut self, parent: usize, i: usize) {
        let t = self.t;
        let child = self.arena[parent].children[i];
        let node = &mut self.arena[child];
        let right = Node {
            keys: node.keys.split_off(t),
            values: node.values.split_off(t),
            children: if node.is_leaf() {
                Vec::new()
            } else {
                node.children.split_off(t)
            },
        };
        let median_key = node.keys.remove(t - 1);
        let median_value = node.values.remove(t - 1);
        let right_id = self.alloc(right);
        let parent = &mut self.arena[parent];
        parent.keys.insert(i, median_key);
        parent.values.insert(i, median_value);
        parent.children.insert(i + 1, right_id);
    }
}

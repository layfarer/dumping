use std::mem;

use super::{node::Node, BPlusTree};

/// Separator và node phải mới sau khi split.
type Split<K> = Option<(K, usize)>;

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    pub(super) fn insert_entry(&mut self, key: K, value: V) -> Option<V> {
        let (old, split) = self.insert_into(self.root, key, value);
        if let Some((separator, right)) = split {
            let root = self.alloc(Node::Internal {
                keys: vec![separator],
                children: vec![self.root, right],
            });
            self.root = root;
        }
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn insert_into(&mut self, id: usize, key: K, value: V) -> (Option<V>, Split<K>) {
        let order = self.order;
        match &mut self.arena[id] {
            Node::Leaf { keys, values, .. } => match keys.binary_search(&key) {
                Ok(i) => (Some(mem::replace(&mut values[i], value)), None),
                Err(i) => {
                    keys.insert(i, key);
                    values.insert(i, value);
                    let split = (keys.len() > order).then(|| self.split_leaf(id));
                    (None, split)
                }
            },
            Node::Internal { keys, children } => {
                let i = keys.partition_point(|k| *k <= key);
                let child = children[i];
                let (old, split) = self.insert_into(child, key, value);
                let Some((separator, right)) = split else {
                    return (old, None);
                };
                let Node::Internal { keys, children } = &mut self.arena[id] else {
                    unreachable!()
                };
                keys.insert(i, separator);
                children.insert(i + 1, right);
                let split = (keys.len() > order).then(|| self.split_internal(id));
                (old, split)
            }
        }
    }

    /// Split leaf: key đầu của nửa phải được COPY lên parent.
    fn split_leaf(&mut self, id: usize) -> (K, usize) {
        let Node::Leaf { keys, values, next } = &mut self.arena[id] else {
            unreachable!()
        };
        let mid = keys.len() / 2;
        let right_keys = keys.split_off(mid);
        let separator = right_keys[0].clone();
        let right = Node::Leaf {
            keys: right_keys,
            values: values.split_off(mid),
            next: *next,
        };
        let right_id = self.alloc(right);
        if let Node::Leaf { next, .. } = &mut self.arena[id] {
            *next = Some(right_id);
        }
        (separator, right_id)
    }

    /// Split internal node: key giữa được MOVE lên parent.
    fn split_internal(&mut self, id: usize) -> (K, usize) {
        let Node::Internal { keys, children } = &mut self.arena[id] else {
            unreachable!()
        };
        let mid = keys.len() / 2;
        let right_keys = keys.split_off(mid + 1);
        let up = keys.remove(mid);
        let right = Node::Internal {
            keys: right_keys,
            children: children.split_off(mid + 1),
        };
        (up, self.alloc(right))
    }
}

use std::{cmp::Ordering, mem};

use super::{Color, Node, RedBlackTree, NIL};

impl<K: Ord, V> RedBlackTree<K, V> {
    pub(super) fn insert_entry(&mut self, key: K, value: V) -> Option<V> {
        let (mut parent, mut side, mut cur) = (NIL, 0, self.root);
        while cur != NIL {
            parent = cur;
            side = match key.cmp(&self.node(cur).key) {
                Ordering::Less => 0,
                Ordering::Greater => 1,
                Ordering::Equal => return Some(mem::replace(&mut self.node_mut(cur).value, value)),
            };
            cur = self.node(cur).child[side];
        }

        let node = Some(Node {
            key,
            value,
            color: Color::Red,
            parent,
            child: [NIL, NIL],
        });
        let id = match self.free.pop() {
            Some(id) => {
                self.arena[id] = node;
                id
            }
            None => {
                self.arena.push(node);
                self.arena.len() - 1
            }
        };
        if parent == NIL {
            self.root = id;
        } else {
            self.node_mut(parent).child[side] = id;
        }
        self.len += 1;
        self.fix_insert(id);
        None
    }

    /// Sửa lỗi hai node red liên tiếp.
    fn fix_insert(&mut self, mut z: usize) {
        while z != self.root && self.is_red(self.node(z).parent) {
            let mut parent = self.node(z).parent;
            // Parent red nên không phải root, grandparent chắc chắn tồn tại.
            let grand = self.node(parent).parent;
            let dir = self.side(grand, parent);
            let uncle = self.node(grand).child[1 - dir];
            if self.is_red(uncle) {
                // Case 1: recolor rồi đẩy lỗi lên grandparent.
                self.set_color(parent, Color::Black);
                self.set_color(uncle, Color::Black);
                self.set_color(grand, Color::Red);
                z = grand;
                continue;
            }
            if self.side(parent, z) != dir {
                // Case 2: dạng zig-zag, rotate thành đường thẳng.
                self.rotate(parent, dir);
                mem::swap(&mut z, &mut parent);
            }
            // Case 3: rotate grandparent.
            self.set_color(parent, Color::Black);
            self.set_color(grand, Color::Red);
            self.rotate(grand, 1 - dir);
        }
        let root = self.root;
        self.set_color(root, Color::Black);
    }
}

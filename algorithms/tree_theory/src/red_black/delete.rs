use std::mem;

use super::{Color, RedBlackTree, NIL};

impl<K: Ord, V> RedBlackTree<K, V> {
    pub(super) fn remove_entry(&mut self, key: &K) -> Option<V> {
        let mut z = self.find(key);
        if z == NIL {
            return None;
        }
        if !self.node(z).child.contains(&NIL) {
            // Hai child: đổi data với successor rồi xóa successor.
            let mut successor = self.node(z).child[1];
            while self.node(successor).child[0] != NIL {
                successor = self.node(successor).child[0];
            }
            self.swap_data(z, successor);
            z = successor;
        }

        let [left, right] = self.node(z).child;
        let x = if left != NIL { left } else { right };
        let parent = self.node(z).parent;
        self.transplant(z, x);
        let removed = self.arena[z].take().expect("node còn sống");
        self.free.push(z);
        self.len -= 1;
        if removed.color == Color::Black {
            self.fix_delete(x, parent);
        }
        Some(removed.value)
    }

    fn swap_data(&mut self, a: usize, b: usize) {
        let mut first = self.arena[a].take().expect("node còn sống");
        let second = self.node_mut(b);
        mem::swap(&mut first.key, &mut second.key);
        mem::swap(&mut first.value, &mut second.value);
        self.arena[a] = Some(first);
    }

    /// `x` đang thiếu một đơn vị black. `x` có thể là NIL nên cần `parent`.
    fn fix_delete(&mut self, mut x: usize, mut parent: usize) {
        while x != self.root && !self.is_red(x) {
            let dir = self.side(parent, x);
            let mut sibling = self.node(parent).child[1 - dir];
            if self.is_red(sibling) {
                // Case 1: đưa về trường hợp sibling black.
                self.set_color(sibling, Color::Black);
                self.set_color(parent, Color::Red);
                self.rotate(parent, dir);
                sibling = self.node(parent).child[1 - dir];
            }
            let near = self.node(sibling).child[dir];
            let far = self.node(sibling).child[1 - dir];
            if !self.is_red(near) && !self.is_red(far) {
                // Case 2: recolor sibling, đẩy phần thiếu lên parent.
                self.set_color(sibling, Color::Red);
                x = parent;
                parent = self.node(x).parent;
                continue;
            }
            if !self.is_red(far) {
                // Case 3: rotate sibling để far child thành red.
                self.set_color(near, Color::Black);
                self.set_color(sibling, Color::Red);
                self.rotate(sibling, 1 - dir);
                sibling = near;
            }
            // Case 4: rotate parent và kết thúc.
            let color = self.node(parent).color;
            let far = self.node(sibling).child[1 - dir];
            self.set_color(sibling, color);
            self.set_color(parent, Color::Black);
            self.set_color(far, Color::Black);
            self.rotate(parent, dir);
            x = self.root;
        }
        self.set_color(x, Color::Black);
    }
}

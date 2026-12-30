use std::collections::VecDeque;

use super::BinaryTree;

impl<T> BinaryTree<T> {
    /// Node, left, right.
    pub fn preorder(&self) -> Vec<&T> {
        let mut out = Vec::with_capacity(self.len());
        let mut stack: Vec<usize> = self.root().map(|r| r.0).into_iter().collect();
        while let Some(id) = stack.pop() {
            let node = &self.arena[id];
            out.push(&node.value);
            // Push right trước để left được lấy ra trước.
            stack.extend(node.children[1]);
            stack.extend(node.children[0]);
        }
        out
    }

    /// Left, node, right.
    pub fn inorder(&self) -> Vec<&T> {
        let mut out = Vec::with_capacity(self.len());
        let mut stack = Vec::new();
        let mut cur = self.root().map(|r| r.0);
        loop {
            while let Some(id) = cur {
                stack.push(id);
                cur = self.arena[id].children[0];
            }
            let Some(id) = stack.pop() else {
                return out;
            };
            out.push(&self.arena[id].value);
            cur = self.arena[id].children[1];
        }
    }

    /// Left, right, node.
    pub fn postorder(&self) -> Vec<&T> {
        // Duyệt node, right, left rồi đảo ngược.
        let mut out = Vec::with_capacity(self.len());
        let mut stack: Vec<usize> = self.root().map(|r| r.0).into_iter().collect();
        while let Some(id) = stack.pop() {
            let node = &self.arena[id];
            out.push(&node.value);
            stack.extend(node.children.iter().flatten().copied());
        }
        out.reverse();
        out
    }

    /// Value theo từng level.
    pub fn levels(&self) -> Vec<Vec<&T>> {
        let mut out = Vec::new();
        let mut queue: VecDeque<usize> = self.root().map(|r| r.0).into_iter().collect();
        while !queue.is_empty() {
            let mut level = Vec::with_capacity(queue.len());
            for _ in 0..queue.len() {
                let node = &self.arena[queue.pop_front().expect("queue còn phần tử")];
                level.push(&node.value);
                queue.extend(node.children.iter().flatten().copied());
            }
            out.push(level);
        }
        out
    }
}

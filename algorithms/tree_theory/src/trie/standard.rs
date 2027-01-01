use std::collections::BTreeMap;

#[derive(Default)]
struct Node {
    children: BTreeMap<char, Node>,
    is_word: bool,
}

/// Trie cơ bản.
#[derive(Default)]
pub struct Trie {
    root: Node,
    len: usize,
}

impl Trie {
    /// Tạo trie rỗng.
    pub fn new() -> Self {
        Self::default()
    }

    /// Số từ đang lưu.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Kiểm tra trie rỗng.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Thêm từ. Trả về `true` nếu từ chưa tồn tại.
    pub fn insert(&mut self, word: &str) -> bool {
        let mut node = &mut self.root;
        for ch in word.chars() {
            node = node.children.entry(ch).or_default();
        }
        let added = !node.is_word;
        node.is_word = true;
        self.len += usize::from(added);
        added
    }

    fn walk(&self, s: &str) -> Option<&Node> {
        s.chars()
            .try_fold(&self.root, |node, ch| node.children.get(&ch))
    }

    /// Kiểm tra từ tồn tại.
    pub fn contains(&self, word: &str) -> bool {
        self.walk(word).is_some_and(|n| n.is_word)
    }

    /// Kiểm tra có từ nào bắt đầu bằng `prefix`.
    pub fn starts_with(&self, prefix: &str) -> bool {
        !self.is_empty() && self.walk(prefix).is_some()
    }

    /// Mọi từ có prefix cho trước, theo thứ tự tăng dần.
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(node) = self.walk(prefix) {
            collect(node, &mut prefix.to_string(), &mut out);
        }
        out
    }

    /// Xóa từ. Trả về `true` nếu từ đã tồn tại.
    pub fn remove(&mut self, word: &str) -> bool {
        let removed = remove(&mut self.root, word.chars());
        self.len -= usize::from(removed);
        removed
    }
}

fn collect(node: &Node, word: &mut String, out: &mut Vec<String>) {
    if node.is_word {
        out.push(word.clone());
    }
    for (&ch, child) in &node.children {
        word.push(ch);
        collect(child, word, out);
        word.pop();
    }
}

fn remove(node: &mut Node, mut rest: std::str::Chars<'_>) -> bool {
    let Some(ch) = rest.next() else {
        return std::mem::replace(&mut node.is_word, false);
    };
    let Some(child) = node.children.get_mut(&ch) else {
        return false;
    };
    let removed = remove(child, rest);
    // Bỏ node không còn tác dụng.
    if !child.is_word && child.children.is_empty() {
        node.children.remove(&ch);
    }
    removed
}

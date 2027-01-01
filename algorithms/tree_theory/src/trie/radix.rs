use std::collections::BTreeMap;

#[derive(Default)]
struct Node {
    /// Nhãn của edge đi vào node này.
    label: String,
    /// Child được tra theo ký tự đầu của nhãn.
    children: BTreeMap<char, Node>,
    is_word: bool,
}

/// Radix tree (compressed trie).
#[derive(Default)]
pub struct RadixTree {
    root: Node,
    len: usize,
}

/// Số byte của longest common prefix, luôn nằm trên ranh giới `char`.
fn common_prefix(a: &str, b: &str) -> usize {
    a.chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .map(|(x, _)| x.len_utf8())
        .sum()
}

impl RadixTree {
    /// Tạo cây rỗng.
    pub fn new() -> Self {
        Self::default()
    }

    /// Số từ đang lưu.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Kiểm tra cây rỗng.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Thêm từ. Trả về `true` nếu từ chưa tồn tại.
    pub fn insert(&mut self, word: &str) -> bool {
        let added = insert(&mut self.root, word);
        self.len += usize::from(added);
        added
    }

    /// Kiểm tra từ tồn tại.
    pub fn contains(&self, word: &str) -> bool {
        let mut node = &self.root;
        let mut rest = word;
        while let Some(first) = rest.chars().next() {
            let Some(child) = node.children.get(&first) else {
                return false;
            };
            let Some(tail) = rest.strip_prefix(child.label.as_str()) else {
                return false;
            };
            node = child;
            rest = tail;
        }
        node.is_word
    }

    /// Mọi từ có prefix cho trước, theo thứ tự tăng dần.
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut node = &self.root;
        let mut rest = prefix;
        let mut path = String::new();
        while let Some(first) = rest.chars().next() {
            let Some(child) = node.children.get(&first) else {
                return Vec::new();
            };
            if let Some(tail) = rest.strip_prefix(child.label.as_str()) {
                rest = tail;
            } else if child.label.starts_with(rest) {
                rest = ""; // Prefix kết thúc giữa một edge.
            } else {
                return Vec::new();
            }
            path.push_str(&child.label);
            node = child;
        }
        let mut out = Vec::new();
        collect(node, &mut path, &mut out);
        out
    }

    /// Xóa từ. Trả về `true` nếu từ đã tồn tại.
    pub fn remove(&mut self, word: &str) -> bool {
        let removed = remove(&mut self.root, word);
        self.len -= usize::from(removed);
        removed
    }

    /// Số node không tính root. Dùng để kiểm tra việc nén.
    pub fn node_count(&self) -> usize {
        fn count(node: &Node) -> usize {
            node.children.values().map(|c| 1 + count(c)).sum()
        }
        count(&self.root)
    }
}

fn insert(node: &mut Node, word: &str) -> bool {
    let Some(first) = word.chars().next() else {
        return !std::mem::replace(&mut node.is_word, true);
    };
    let Some(child) = node.children.get_mut(&first) else {
        node.children.insert(
            first,
            Node {
                label: word.to_string(),
                children: BTreeMap::new(),
                is_word: true,
            },
        );
        return true;
    };
    let p = common_prefix(&child.label, word);
    if p < child.label.len() {
        // Split edge: child cũ trở thành con của node trung gian.
        let suffix = child.label.split_off(p);
        let mut old = std::mem::take(child);
        child.label = std::mem::replace(&mut old.label, suffix);
        let key = old.label.chars().next().expect("suffix khác rỗng");
        child.children.insert(key, old);
    }
    insert(child, &word[p..])
}

fn remove(node: &mut Node, word: &str) -> bool {
    let Some(first) = word.chars().next() else {
        return std::mem::replace(&mut node.is_word, false);
    };
    let Some(child) = node.children.get_mut(&first) else {
        return false;
    };
    let Some(rest) = word.strip_prefix(child.label.as_str()) else {
        return false;
    };
    if !remove(child, rest) {
        return false;
    }
    if !child.is_word {
        match child.children.len() {
            0 => {
                node.children.remove(&first);
            }
            1 => {
                // Merge với child duy nhất.
                let (_, only) = child.children.pop_first().expect("có đúng một child");
                child.label.push_str(&only.label);
                child.children = only.children;
                child.is_word = only.is_word;
            }
            _ => {}
        }
    }
    true
}

fn collect(node: &Node, path: &mut String, out: &mut Vec<String>) {
    if node.is_word {
        out.push(path.clone());
    }
    for child in node.children.values() {
        let len = path.len();
        path.push_str(&child.label);
        collect(child, path, out);
        path.truncate(len);
    }
}

//! Chạy: `cargo run --example autocomplete -- te`.

use tree_theory::RadixTree;

fn main() {
    let mut tree = RadixTree::new();
    for word in ["tea", "team", "ten", "tree", "trie", "to", "in", "inn"] {
        tree.insert(word);
    }
    let prefix = std::env::args().nth(1).unwrap_or_else(|| "te".to_string());
    for word in tree.words_with_prefix(&prefix) {
        println!("{word}");
    }
}

use std::collections::BTreeSet;

use proptest::prelude::*;
use tree_theory::{RadixTree, Trie};

#[test]
fn radix_compresses_and_merges() {
    let mut tree = RadixTree::new();
    for word in ["tea", "ten", "to", "in", "inn"] {
        tree.insert(word);
    }
    assert_eq!(tree.node_count(), 7);
    assert_eq!(tree.words_with_prefix("t"), ["tea", "ten", "to"]);
    assert!(tree.remove("to"));
    assert_eq!(tree.node_count(), 5);
}

#[test]
fn unicode_split() {
    let mut tree = RadixTree::new();
    tree.insert("cây");
    tree.insert("câu");
    assert!(tree.contains("cây") && tree.contains("câu"));
    assert!(!tree.contains("câ"));
}

proptest! {
    #[test]
    fn matches_std(
        ops in prop::collection::vec((any::<bool>(), "[abâ]{0,6}"), 0..300),
        prefix in "[abâ]{0,3}",
    ) {
        let (mut trie, mut radix, mut model) = (Trie::new(), RadixTree::new(), BTreeSet::new());
        for (is_insert, word) in ops {
            let expected = if is_insert {
                model.insert(word.clone())
            } else {
                model.remove(&word)
            };
            if is_insert {
                prop_assert_eq!(trie.insert(&word), expected);
                prop_assert_eq!(radix.insert(&word), expected);
            } else {
                prop_assert_eq!(trie.remove(&word), expected);
                prop_assert_eq!(radix.remove(&word), expected);
            }
            prop_assert_eq!(trie.contains(&word), model.contains(&word));
            prop_assert_eq!(radix.contains(&word), model.contains(&word));
        }
        let expected: Vec<_> = model.iter().filter(|w| w.starts_with(&prefix)).cloned().collect();
        prop_assert_eq!(trie.words_with_prefix(&prefix), expected.clone());
        prop_assert_eq!(radix.words_with_prefix(&prefix), expected);
        prop_assert_eq!(radix.len(), model.len());
    }
}

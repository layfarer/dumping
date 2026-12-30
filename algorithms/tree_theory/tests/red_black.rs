use std::collections::BTreeMap;

use proptest::prelude::*;
use tree_theory::{RedBlackTree, TreeMap};

#[test]
fn sorted_insert_stays_balanced() {
    let mut tree = RedBlackTree::new();
    for i in 0..10_000 {
        tree.insert(i, i);
    }
    tree.check_invariants();
    // Height tối đa là 2 log2(n + 1).
    assert!(tree.height() <= 28);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    #[test]
    fn matches_std(ops in prop::collection::vec((0u8..5, any::<u8>(), any::<u32>()), 0..800)) {
        let (mut tree, mut model) = (RedBlackTree::new(), BTreeMap::new());
        for (op, k, v) in ops {
            if op < 3 {
                prop_assert_eq!(tree.insert(k, v), model.insert(k, v));
            } else {
                prop_assert_eq!(tree.remove(&k), model.remove(&k));
            }
            tree.check_invariants();
            prop_assert_eq!(tree.get(&k), model.get(&k));
        }
        prop_assert!(tree.entries().into_iter().eq(model.iter()));
        for k in model.keys().copied().collect::<Vec<_>>() {
            prop_assert_eq!(tree.remove(&k), model.remove(&k));
            tree.check_invariants();
        }
        prop_assert!(tree.is_empty());
    }
}

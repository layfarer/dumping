use std::collections::BTreeMap;

use proptest::prelude::*;
use tree_theory::{BTree, TreeMap};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn matches_std(
        t in 2usize..6,
        ops in prop::collection::vec((0u8..5, any::<u8>(), any::<u32>()), 0..800),
    ) {
        let (mut tree, mut model) = (BTree::with_degree(t), BTreeMap::new());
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

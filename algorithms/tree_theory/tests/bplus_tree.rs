use std::collections::BTreeMap;

use proptest::prelude::*;
use tree_theory::{BPlusTree, TreeMap};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn matches_std(
        order in 3usize..9,
        ops in prop::collection::vec((0u8..5, any::<u8>(), any::<u32>()), 0..800),
        a in any::<u8>(),
        b in any::<u8>(),
    ) {
        let (mut tree, mut model) = (BPlusTree::with_order(order), BTreeMap::new());
        for (op, k, v) in ops {
            if op < 3 {
                prop_assert_eq!(tree.insert(k, v), model.insert(k, v));
            } else {
                prop_assert_eq!(tree.remove(&k), model.remove(&k));
            }
            tree.check_invariants();
            prop_assert_eq!(tree.get(&k), model.get(&k));
        }
        let (lo, hi) = (a.min(b), a.max(b));
        prop_assert!(tree.range(&lo, &hi).eq(model.range(lo..=hi)));
        for k in model.keys().copied().collect::<Vec<_>>() {
            prop_assert_eq!(tree.remove(&k), model.remove(&k));
            tree.check_invariants();
        }
        prop_assert!(tree.is_empty());
    }
}

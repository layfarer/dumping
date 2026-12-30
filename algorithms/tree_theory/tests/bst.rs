use std::collections::BTreeMap;

use proptest::prelude::*;
use tree_theory::{Bst, TreeMap};

#[test]
fn degenerate_tree_does_not_overflow() {
    let mut tree = Bst::new();
    for i in 0..20_000 {
        tree.insert(i, i);
    }
    assert_eq!(tree.height(), 20_000);
    assert_eq!(tree.remove(&19_999), Some(19_999));
}

proptest! {
    #[test]
    fn matches_std(ops in prop::collection::vec((any::<bool>(), 0u8..64, any::<u32>()), 0..500)) {
        let (mut tree, mut model) = (Bst::new(), BTreeMap::new());
        for (is_insert, k, v) in ops {
            if is_insert {
                prop_assert_eq!(tree.insert(k, v), model.insert(k, v));
            } else {
                prop_assert_eq!(tree.remove(&k), model.remove(&k));
            }
            prop_assert_eq!(tree.len(), model.len());
            prop_assert_eq!(tree.get(&k), model.get(&k));
        }
        prop_assert!(tree.iter().eq(model.iter()));
    }
}

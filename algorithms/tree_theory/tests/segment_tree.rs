use proptest::prelude::*;
use tree_theory::{
    segment_tree::{Gcd, Min, Sum},
    LazySegmentTree, RangeQuery, SegmentTree,
};

#[test]
fn example_from_theory() {
    let mut tree = SegmentTree::<Sum>::new(&[5, 2, 7, 1, 3, 6]);
    assert_eq!(tree.query(1..5), 13);
    tree.update(3, 5);
    assert_eq!(tree.query(0..6), 28);
}

#[test]
fn other_monoids() {
    assert_eq!(SegmentTree::<Min>::new(&[4, 2, 9]).query(0..3), 2);
    assert_eq!(SegmentTree::<Gcd>::new(&[12, 18, 24]).query(0..3), 6);
    assert_eq!(SegmentTree::<Sum>::new(&[]).query(0..0), 0);
}

proptest! {
    #[test]
    fn lazy_matches_vec(
        mut data in prop::collection::vec(-1000i64..1000, 1..100),
        ops in prop::collection::vec((any::<usize>(), any::<usize>(), -100i64..100), 0..100),
    ) {
        let mut tree = LazySegmentTree::new(&data);
        for (a, b, delta) in ops {
            let (a, b) = (a % (data.len() + 1), b % (data.len() + 1));
            let range = a.min(b)..a.max(b);
            prop_assert_eq!(tree.query(range.clone()), data[range.clone()].iter().sum::<i64>());
            tree.range_add(range.clone(), delta);
            data[range].iter_mut().for_each(|x| *x += delta);
        }
        prop_assert_eq!(tree.query(0..data.len()), data.iter().sum::<i64>());
    }
}

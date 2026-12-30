use tree_theory::{binary_tree::Side, BinaryTree};

fn sample() -> BinaryTree<char> {
    BinaryTree::from_level_order([
        Some('A'),
        Some('B'),
        Some('C'),
        Some('D'),
        Some('E'),
        None,
        Some('F'),
    ])
}

fn text(values: Vec<&char>) -> String {
    values.into_iter().collect()
}

#[test]
fn traversals_match_theory() {
    let tree = sample();
    assert_eq!(text(tree.preorder()), "ABDECF");
    assert_eq!(text(tree.inorder()), "DBEACF");
    assert_eq!(text(tree.postorder()), "DEBFCA");
    assert_eq!(
        tree.levels().concat().into_iter().collect::<String>(),
        "ABCDEF"
    );
}

#[test]
fn metrics_lca_and_invert() {
    let mut tree = sample();
    assert_eq!((tree.len(), tree.height(), tree.diameter()), (6, 3, 4));
    assert!(tree.is_balanced());

    let b = tree.child(tree.root().unwrap(), Side::Left).unwrap();
    let d = tree.child(b, Side::Left).unwrap();
    let e = tree.child(b, Side::Right).unwrap();
    assert_eq!(tree.lca(d, e), b);
    assert_eq!(tree.lca(d, b), b);

    tree.invert();
    assert_eq!(text(tree.inorder()), "FCAEBD");
}

#[test]
fn empty_and_degenerate() {
    let empty = BinaryTree::<u8>::from_level_order([None]);
    assert_eq!((empty.height(), empty.diameter()), (0, 0));
    assert!(empty.inorder().is_empty());

    let mut chain = BinaryTree::new();
    let mut last = chain.set_root(0).unwrap();
    for i in 1..100_000 {
        last = chain.add_child(last, Side::Right, i).unwrap();
    }
    assert!(chain
        .add_child(chain.root().unwrap(), Side::Right, 0)
        .is_none());
    assert_eq!(chain.height(), 100_000);
    assert_eq!(chain.postorder().len(), 100_000);
    assert!(!chain.is_balanced());
}

use tree_theory::MerkleTree;

#[test]
fn proofs_verify_for_every_size() {
    for n in 1..40u32 {
        let blocks: Vec<_> = (0..n).map(u32::to_le_bytes).collect();
        let tree = MerkleTree::from_blocks(&blocks).unwrap();
        for (i, block) in blocks.iter().enumerate() {
            let proof = tree.prove(i).unwrap();
            assert!(proof.verify(block, &tree.root()));
            assert!(!proof.verify(b"khac", &tree.root()));
        }
        assert!(tree.prove(n as usize).is_none());
    }
}

#[test]
fn update_and_diff() {
    let mut blocks = vec!["a", "b", "c", "d", "e"];
    let old = MerkleTree::from_blocks(&blocks).unwrap();
    let mut new = MerkleTree::from_blocks(&blocks).unwrap();
    assert!(new.update(4, b"x"));
    blocks[4] = "x";
    assert_eq!(new.root(), MerkleTree::from_blocks(&blocks).unwrap().root());
    assert_eq!(old.diff(&new), Some(vec![4]));
    assert!(MerkleTree::from_blocks::<&str>(&[]).is_none());
}

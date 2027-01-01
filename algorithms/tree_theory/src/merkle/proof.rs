use super::{leaf_hash, node_hash, Hash, MerkleTree};

/// Phía của sibling so với node đang tính.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Sibling nằm bên trái.
    Left,
    /// Sibling nằm bên phải.
    Right,
}

/// Inclusion proof. Proof xác nhận data thuộc cây, không xác nhận index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// Các sibling từ leaf lên root.
    pub steps: Vec<(Hash, Side)>,
}

impl Proof {
    /// Kiểm tra `data` với root tin cậy.
    pub fn verify(&self, data: &[u8], root: &Hash) -> bool {
        let computed =
            self.steps
                .iter()
                .fold(leaf_hash(data), |hash, (sibling, side)| match side {
                    Side::Left => node_hash(sibling, &hash),
                    Side::Right => node_hash(&hash, sibling),
                });
        computed == *root
    }
}

impl MerkleTree {
    /// Sinh proof cho leaf `index`.
    pub fn prove(&self, mut index: usize) -> Option<Proof> {
        if index >= self.leaf_count() {
            return None;
        }
        let mut steps = Vec::new();
        for level in &self.levels[..self.levels.len() - 1] {
            let sibling = index ^ 1;
            if let Some(&hash) = level.get(sibling) {
                let side = if sibling < index {
                    Side::Left
                } else {
                    Side::Right
                };
                steps.push((hash, side));
            }
            index /= 2;
        }
        Some(Proof { steps })
    }
}

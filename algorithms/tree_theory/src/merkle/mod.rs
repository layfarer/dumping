//! Merkle tree dùng SHA-256, tách miền leaf và node theo RFC 6962.

mod proof;

use sha2::{Digest, Sha256};

pub use proof::{Proof, Side};

/// Giá trị SHA-256.
pub type Hash = [u8; 32];

fn leaf_hash(data: &[u8]) -> Hash {
    Sha256::new()
        .chain_update([0x00])
        .chain_update(data)
        .finalize()
        .into()
}

fn node_hash(left: &Hash, right: &Hash) -> Hash {
    Sha256::new()
        .chain_update([0x01])
        .chain_update(left)
        .chain_update(right)
        .finalize()
        .into()
}

/// Merkle tree. `levels[0]` là leaf, level cuối chỉ có root.
pub struct MerkleTree {
    levels: Vec<Vec<Hash>>,
}

impl MerkleTree {
    /// Xây cây. Trả về `None` nếu không có block nào.
    pub fn from_blocks<T: AsRef<[u8]>>(blocks: &[T]) -> Option<Self> {
        if blocks.is_empty() {
            return None;
        }
        let mut levels = vec![blocks
            .iter()
            .map(|b| leaf_hash(b.as_ref()))
            .collect::<Vec<_>>()];
        while levels[levels.len() - 1].len() > 1 {
            let next = levels[levels.len() - 1]
                .chunks(2)
                .map(parent_hash)
                .collect();
            levels.push(next);
        }
        Some(Self { levels })
    }

    /// Root hash.
    pub fn root(&self) -> Hash {
        self.levels[self.levels.len() - 1][0]
    }

    /// Số leaf.
    pub fn leaf_count(&self) -> usize {
        self.levels[0].len()
    }

    /// Thay một block và hash lại các ancestor. Trả về `false` nếu index sai.
    pub fn update(&mut self, mut index: usize, data: &[u8]) -> bool {
        if index >= self.leaf_count() {
            return false;
        }
        self.levels[0][index] = leaf_hash(data);
        for level in 1..self.levels.len() {
            index /= 2;
            let below = &self.levels[level - 1];
            let pair = &below[2 * index..below.len().min(2 * index + 2)];
            self.levels[level][index] = parent_hash(pair);
        }
        true
    }

    /// Index các leaf khác nhau. Trả về `None` nếu số leaf khác nhau.
    pub fn diff(&self, other: &Self) -> Option<Vec<usize>> {
        if self.leaf_count() != other.leaf_count() {
            return None;
        }
        let mut out = Vec::new();
        self.diff_node(other, self.levels.len() - 1, 0, &mut out);
        Some(out)
    }

    fn diff_node(&self, other: &Self, level: usize, i: usize, out: &mut Vec<usize>) {
        if self.levels[level][i] == other.levels[level][i] {
            return;
        }
        if level == 0 {
            out.push(i);
            return;
        }
        let below = self.levels[level - 1].len();
        for child in (2 * i)..below.min(2 * i + 2) {
            self.diff_node(other, level - 1, child, out);
        }
    }
}

/// Node lẻ được đưa thẳng lên, không nhân đôi.
fn parent_hash(pair: &[Hash]) -> Hash {
    match pair {
        [left, right] => node_hash(left, right),
        [only] => *only,
        _ => unreachable!("mỗi nhóm có một hoặc hai hash"),
    }
}

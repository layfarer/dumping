//! Trie và radix tree lưu tập string Unicode.
//!
//! Đơn vị của trie là `char`. Độ sâu recursion tỉ lệ với độ dài string.

mod radix;
mod standard;

pub use radix::RadixTree;
pub use standard::Trie;

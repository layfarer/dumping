//! Ch6 - Partitioning: how to split data across nodes without reshuffling everything.
//!
//! `has(key) % N` is simple, but changing N moves almost every key.
//! Consistent hashing (a hash ring with virtual nodes) moves only ~1/N of the keys.

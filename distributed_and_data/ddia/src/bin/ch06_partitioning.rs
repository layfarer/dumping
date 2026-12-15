//! Ch6 - Partitioning: how to split data across nodes without reshuffling everything.
//!
//! `has(key) % N` is simple, but changing N moves almost every key.
//! Consistent hashing (a hash ring with virtual nodes) moves only ~1/N of the keys.

use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

const KEYS: u32 = 10_000;
const VNODES: u32 = 64; // virtual nodes per physical node, to even out the load

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn mod_n(key: u32, nodes: u64) -> u64 {
    hash(&key) % nodes
}

/// Place every node at many points on a ring of u64 hash values.
fn build_ring(nodes: usize) -> BTreeMap<u64, usize> {
    let mut ring = BTreeMap::new();
    for node in 0..nodes {
        for vnode in 0..VNODES {
            ring.insert(hash(&(node, vnode)), node);
        }
    }
    ring
}

/// A key belongs to the first node clockwise from its hash (wrapping around)
fn ring_lookup(ring: &BTreeMap<u64, usize>, key: u32) -> usize {
    let h = hash(&key);
    let (_, &node) = ring
        .range(h..)
        .next()
        .or_else(|| ring.iter().next())
        .expect("ring is empty");
    node
}

fn pct(count: usize) -> f64 {
    100.0 * count as f64 / KEYS as f64
}

fn main() {
    println!("Adding a 5th node to a 4-node cluster ({KEYS} keys). Ideal: move 1/5 = 20%.\n");

    let moved_mod = (0..KEYS).filter(|&k| mod_n(k, 4) != mod_n(k, 5)).count();
    println!("hash % N          : {:5.1}% of keys moved", pct(moved_mod));

    let (ring4, ring5) = (build_ring(4), build_ring(5));
    let moved_ring = (0..KEYS)
        .filter(|&k| ring_lookup(&ring4, k) != ring_lookup(&ring5, k))
        .count();
    println!("consistent hashing: {:5.1}% of keys moved", pct(moved_ring));

    println!("\nLoad per node on the 5-node ring (even-ish thanks to virtual nodes):");
    let mut load = [0usize; 5];
    for k in 0..KEYS {
        load[ring_lookup(&ring5, k)] += 1;
    }
    for (node, count) in load.iter().enumerate() {
        println!("  node {node}: {count:>5} keys ({:4.1}%)", pct(*count));
    }
}

use std::{collections::BTreeMap, hint::black_box};

use criterion::{criterion_group, criterion_main, Criterion};
use tree_theory::{BPlusTree, BTree, Bst, RedBlackTree, TreeMap};

const N: u64 = 10_000;

/// Dãy key xáo trộn, tránh làm BST suy biến.
fn keys() -> Vec<u64> {
    (0..N)
        .map(|i| i.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .collect()
}

fn run<M: TreeMap<u64, u64>>(mut map: M, keys: &[u64]) -> u64 {
    for &k in keys {
        map.insert(k, k);
    }
    keys.iter()
        .filter_map(|k| map.get(k))
        .fold(0, |a, &v| a ^ v)
}

fn compare(c: &mut Criterion) {
    let keys = keys();
    let mut group = c.benchmark_group("insert_and_get");
    group.bench_function("bst", |b| b.iter(|| run(Bst::new(), black_box(&keys))));
    group.bench_function("red_black", |b| {
        b.iter(|| run(RedBlackTree::new(), black_box(&keys)))
    });
    group.bench_function("btree", |b| b.iter(|| run(BTree::new(), black_box(&keys))));
    group.bench_function("bplus_tree", |b| {
        b.iter(|| run(BPlusTree::new(), black_box(&keys)))
    });
    group.bench_function("std_btreemap", |b| {
        b.iter(|| {
            let mut map = BTreeMap::new();
            for &k in black_box(&keys) {
                map.insert(k, k);
            }
            keys.iter()
                .filter_map(|k| map.get(k))
                .fold(0, |a, &v| a ^ v)
        })
    });
    group.finish();
}

criterion_group!(benches, compare);
criterion_main!(benches);

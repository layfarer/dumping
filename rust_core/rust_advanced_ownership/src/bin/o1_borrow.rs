//! Reborrow, two-phase borrow and non-lexical lifetimes (NLL).

use std::collections::HashMap;

fn push_one(v: &mut Vec<usize>) {
    v.push(1);
}

fn main() {
    let mut v = vec![10, 20];

    // Reborrow: `r` is lent out temporarily, not moved
    let r = &mut v;
    push_one(r); // implicit `&mut *r`
    r.push(2); // `r` is still usable

    // Two-phase borrow: the argument is read before `&mut v` becomes active
    v.push(v.len());

    // NLL: a borrow ends at its last use, not at the end of the scope
    let first = &v[0];
    println!("first = {first}");
    v.push(3);

    // Disjoint borrows of one slice
    let (left, right) = v.split_at_mut(2);
    left[0] += right[0];
    println!("v = {v:?}");

    // Entry API: one lookup and no overlapping borrows
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in "a b a c a".split_whitespace() {
        *counts.entry(word).or_default() += 1;
    }
    println!("count of a = {}", counts["a"]);
}

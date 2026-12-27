//! Lesson 7: deadlock, and how a global lock order prevents it.

use std::{sync::Mutex, thread};

struct Account {
    id: u32,
    balance: Mutex<i64>,
}

/// Always locks the smaller id first, so a waiting cycle cannot form.
fn transfer(from: &Account, to: &Account, amount: i64) {
    assert_ne!(from.id, to.id, "locking the same mutex twice would hang");
    let (first, second) = if from.id < to.id {
        (from, to)
    } else {
        (to, from)
    };
    let mut first_guard = first.balance.lock().unwrap();
    let mut second_guard = second.balance.lock().unwrap();
    let (source, target) = if first.id == from.id {
        (&mut first_guard, &mut second_guard)
    } else {
        (&mut second_guard, &mut first_guard)
    };
    **source -= amount;
    **target += amount;
}

fn main() {
    let a = Account {
        id: 1,
        balance: Mutex::new(1_000),
    };
    let b = Account {
        id: 2,
        balance: Mutex::new(1_000),
    };

    // Opposite directions at the same time: the classic deadlock setup
    thread::scope(|s| {
        s.spawn(|| (0..10_000).for_each(|_| transfer(&a, &b, 1)));
        s.spawn(|| (0..10_000).for_each(|_| transfer(&b, &a, 1)));
    });

    println!(
        "a = {}, b = {}",
        a.balance.lock().unwrap(),
        b.balance.lock().unwrap()
    );
}

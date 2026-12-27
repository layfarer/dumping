//! `Cow` (clone on write) and drop order.

use std::borrow::Cow;

/// Allocates only when the input really has to change.
fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        Cow::Owned(input.replace('\t', "    "))
    } else {
        Cow::Borrowed(input)
    }
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    for input in ["clean", "has\ttab"] {
        let out = normalize(input);
        println!("{out:?} allocated={}", matches!(out, Cow::Owned(_)));
    }

    let _a = Noisy("a");
    let _b = Noisy("b"); // locals drop in reverse order: b before a
    let _ = Noisy("temporary"); // `_` does not bind, so it drops immediately
    let c = Noisy("c");
    drop(c); // moves `c` into `drop`
    println!("end of main");
}

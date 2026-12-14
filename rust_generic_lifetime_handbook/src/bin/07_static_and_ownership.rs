//! Lesson 07: `'static`, `T: 'static` bounds, threads and `Cow`.
//!
//! `&'static T` : a reference valid for the rest of the program.
//! `T: 'static` : a type holding no short-lived borrows. An owned `String`
//!                satisfies it even though the value may be dropped early.

use std::{borrow::Cow, fmt::Debug, thread};

const GREETING: &str = "string literals are &'static str";

fn keep_forever<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    Box::new(value)
}

/// `thread::spawn` demands `'static` because the thread may outlive the caller.
fn spawn_owned(data: Vec<u32>) -> u32 {
    thread::spawn(move || data.iter().sum())
        .join()
        .expect("worker does not panic")
}

/// Scoped threads are joined before the scope returns, so borrowing is fine.
fn sum_borrowed(data: &[u32]) -> u32 {
    let (left, right) = data.split_at(data.len() / 2);
    thread::scope(|s| {
        let l = s.spawn(|| left.iter().sum::<u32>());
        let r = s.spawn(|| right.iter().sum::<u32>());
        l.join().expect("left") + r.join().expect("right")
    })
}

/// `Cow` (clone on write): borrow when nothing changes, allocate only if needed.
fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        Cow::Owned(input.replace('\t', "    "))
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    println!("{GREETING}");

    let owned = String::from("owned data is 'static as a type");
    println!("{:?}", keep_forever(owned));

    println!("spawned = {}", spawn_owned(vec![1, 2, 3]));
    println!("scoped  = {}", sum_borrowed(&[1, 2, 3, 4]));

    for input in ["clean", "has\ttab"] {
        match normalize(input) {
            Cow::Borrowed(s) => println!("borrowed: {s}"),
            Cow::Owned(s) => println!("owned   : {s}"),
        }
    }

    // `Box::leak` creates a real `&'static` at runtime by never freeing memory.
    // Use it sparingly, e.g. for configuration loaded once at startup.
    let leaked: &'static str = Box::leak(format!("pid {}", std::process::id()).into_boxed_str());
    println!("{leaked}");
}

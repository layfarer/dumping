//! Lesson 02: trait bounds, `where` clauses, `impl Trait`, conditional impls.
//!
//! A bound is a two-way contract: the caller must satisfy it,
//! and the function body may rely on it (and on nothing else).

use std::{
    collections::HashMap,
    fmt::{self, Display},
    hash::Hash,
};

trait Summary {
    fn author(&self) -> String;

    /// Default method: implementors get it for free and may override it.
    fn summarize(&self) -> String {
        format!("(read more from {})", self.author())
    }
}

struct Post {
    user: String,
}

impl Summary for Post {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

/// `impl Trait` in argument position is an anonymous generic parameter.
/// The caller cannot name it with a turbofish.
fn notify(item: &impl Summary) {
    println!("notify: {}", item.summarize());
}

/// A `where` clause keeps the signature readable when bounds grow.
/// Bounds can also constrain types that are not bare parameters.
fn frequencies<I>(items: I) -> HashMap<I::Item, usize>
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

/// `impl Trait` in return position: ONE concrete type, hidden from the caller.
/// It cannot return different types from different branches.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

struct Wrapper<T>(Vec<T>);

/// Conditional impl: `Wrapper<T>` is printable only when `T` is.
/// Put bounds on `impl` blocks rather than on the struct definition,
/// so the type itself stays usable for every `T`.
impl<T: Display> Display for Wrapper<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            item.fmt(f)?;
        }
        f.write_str("]")
    }
}

/// Blanket impl: every `Display` type automatically gets `shout`.
/// std uses the same trick to give `to_string` to all `Display` types.
trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display + ?Sized> Shout for T {
    fn shout(&self) -> String {
        self.to_string().to_uppercase()
    }
}

fn main() {
    notify(&Post { user: "ferris".into() });

    let counts = frequencies("mississippi".chars());
    println!("count of 's': {}", counts[&'s']);

    println!("evens: {:?}", evens(10).collect::<Vec<_>>());

    // `{:.2}` is forwarded to each element by `item.fmt(f)`.
    println!("{:.2}", Wrapper(vec![1.0, 2.5]));

    // `str` is unsized, which works thanks to the `?Sized` bound above.
    println!("{}", "quiet".shout());
}

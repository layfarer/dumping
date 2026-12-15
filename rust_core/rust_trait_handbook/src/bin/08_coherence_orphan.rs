//! Ch08: Coherence, the orphan rule, and the newtype pattern
//!
//! Coherence: for any (Trait, Type) pair there must be AT MOST ONE impl in the
//! whole program, otherwise the compiler could not know which to pick.
//!
//! Orphan rule (simplified): you may write `impl Trait for Type` only if the
//! TRAIT or the TYPE (or a type in the trait's generic arguments) is defined in
//! YOUR crate.
//!
//!   local trait   + foreign type  -> OK
//!   foreign trait + local type    -> OK
//!   foreign trait + foreign type  -> ERROR E0117
//!
//! Why: if two crates could both write `impl Display for Vec<u8>`, linking them
//! together would be ambiguous.
#![allow(dead_code)]

use std::fmt;
use std::ops::{Deref, DerefMut};

// ---------------------------------------------------------------------------
// 1. Local trait for a foreign type: OK
// ---------------------------------------------------------------------------
trait Double {
    fn double(&self) -> Self;
}
impl Double for i32 {
    fn double(&self) -> i32 {
        self * 2
    }
}

// ---------------------------------------------------------------------------
// 2. Foreign trait for a local type: OK
// ---------------------------------------------------------------------------
struct Meters(f64);
impl fmt::Display for Meters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} m", self.0)
    }
}

// Foreign trait, foreign Self type, but a LOCAL type in the trait arguments: OK.
// (`From<Meters>` mentions `Meters`, and no uncovered type parameter comes first.)
impl From<Meters> for f64 {
    fn from(m: Meters) -> f64 {
        m.0
    }
}

// ---------------------------------------------------------------------------
// 3. Foreign trait for a foreign type: ERROR
// ---------------------------------------------------------------------------
// impl fmt::Display for Vec<String> { .. }
//   ^ error[E0117]: only traits defined in the current crate can be
//     implemented for types defined outside of the crate

// ---------------------------------------------------------------------------
// 4. The newtype pattern: wrap the foreign type in a local tuple struct
// ---------------------------------------------------------------------------
struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

// Downside: the wrapper has none of Vec's methods. Restore them with Deref.
impl Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}
impl DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Vec<String> {
        &mut self.0
    }
}
// Don't abuse Deref to fake inheritance between your own types. It is meant
// for smart-pointer-like wrappers. Otherwise forward only the methods you need.

// ---------------------------------------------------------------------------
// 5. Overlapping impls are rejected
// ---------------------------------------------------------------------------
trait Describe {
    fn describe(&self) -> String;
}
impl<T: fmt::Debug> Describe for T {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}
// impl Describe for String { .. }
//   ^ error[E0119]: conflicting implementations of trait `Describe` for type `String`
//     because String: Debug already matches the blanket impl above.
//   Specialization (letting the narrower impl win) is still unstable.
//
// Even for a type that does NOT implement Debug today, the compiler may reject
// the overlap if an upstream crate is allowed to add that impl later.
// That is why adding a blanket impl to a published crate is a breaking change.

fn main() {
    println!("{}", 21.double());

    let m = Meters(3.5);
    println!("{m}");
    let raw: f64 = Meters(1.25).into();
    println!("{raw}");

    let mut w = Wrapper(vec!["a".into(), "b".into()]);
    w.push("c".into()); // Vec::push via DerefMut
    println!("{w} (len {})", w.len()); // Display is ours, len() via Deref

    println!("{}", "plain str".describe());
}



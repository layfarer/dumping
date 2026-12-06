//! Ch06: Associated types, associated consts, default type parameters
//!
//! Generic trait parameter vs associated type:
//!
//!   trait Convert<T>                  -> a type can implement it MANY times (once per T)
//!   trait Container { type Item; }    -> a type implements it ONCE, and the
//!                                     implementation picks `Item`
//!
//! Use an associated type when the type is "determined by" the implementor
//! (`Iterator::Item`, `Deref::Target`, `Add::Output`). It keeps signatures short:
//! `fn f<C: Container>(c: C)` instead of `fn f<C: Container<I>, I>(c: C)`.
#![allow(dead_code)]

use std::fmt::Debug;

// ---------------------------------------------------------------------------
// 1. Associated type + associated const + defaults
// ---------------------------------------------------------------------------
trait Container {
    // Associated type, with a bound that every implementor must satisfy.
    type Item: Debug;

    // Associated consts: required (no default) or provided (with default).
    const NAME: &'static str;
    const CAPACITY: usize = 8;

    fn get(&self, i: usize) -> Option<&Self::Item>;

    // Default method using the associated type.
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }

    // Associated function using associated consts.
    fn describe() -> String {
        format!("{} (capacity {})", Self::NAME, Self::CAPACITY)
    }
}

struct Stack<T>(Vec<T>);

impl<T: Debug> Container for Stack<T> {
    type Item = T;
    const NAME: &'static str = "Stack";
    // CAPACITY keeps its default of 8.

    fn get(&self, i: usize) -> Option<&T> {
        self.0.get(i)
    }
}

struct Ring(Vec<u8>);

impl Container for Ring {
    type Item = u8;
    const NAME: &'static str = "Ring";
    const CAPACITY: usize = 64; // override the default

    fn get(&self, i: usize) -> Option<&u8> {
        self.0.get(i % self.0.len().max(1))
    }
}

// Generic code sees the associated type as `C::Item` (or `<C as Container>::Item`).
fn show_first<C: Container>(c: &C) {
    println!("{} first = {:?} (cap {})", C::NAME, c.first(), C::CAPACITY);
}

// Constrain the associated type to a concrete type with `Trait<Assoc = Type>`.
fn first_or_zero<C: Container<Item = i32>>(c: &C) -> i32 {
    c.first().copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 2. Generic trait parameter with a DEFAULT: `Rhs = Self`
// ---------------------------------------------------------------------------
// This is how `std::ops::Add` is defined. A type may implement the trait for
// several `Rhs`, and each impl chooses its own `Output`.
trait Combine<Rhs = Self> {
    type Output;
    fn combine(self, rhs: Rhs) -> Self::Output;
}

impl Combine for i32 {
    // `Combine` == `Combine<i32>` thanks to the default
    type Output = i32;
    fn combine(self, rhs: i32) -> i32 {
        self + rhs
    }
}
impl Combine<&str> for i32 {
    type Output = String;
    fn combine(self, rhs: &str) -> String {
        format!("{self}{rhs}")
    }
}

// ---------------------------------------------------------------------------
// 3. Associated types and trait objects: you must name them
// ---------------------------------------------------------------------------
trait Producer {
    type Output;
    fn produce(&mut self) -> Self::Output;
}

struct Counter(u32);
impl Producer for Counter {
    type Output = u32;
    fn produce(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}
struct Echo;
impl Producer for Echo {
    type Output = u32;
    fn produce(&mut self) -> u32 {
        42
    }
}

// `dyn Producer` alone is an error. You must fix `Output`:
fn run_all(ps: &mut [Box<dyn Producer<Output = u32>>]) -> Vec<u32> {
    ps.iter_mut().map(|p| p.produce()).collect()
}

// Note: `Container` above has associated consts, so `dyn Container` is NOT
// dyn compatible (rule 2 in ch04), even if you name `Item`.

fn main() {
    println!("--- associated type + consts");
    let s = Stack(vec![10, 20]);
    let r = Ring(vec![1, 2, 3]);
    show_first(&s);
    show_first(&r);
    println!("{}", Stack::<i32>::describe());
    println!("{}", Ring::describe());
    println!("first_or_zero = {}", first_or_zero(&s));
    println!("ring wraps: {:?}", r.get(4));
    // first_or_zero(&r); // error: `Ring::Item` is u8, expected i32

    println!("--- default type parameter");
    let a: i32 = 5;
    println!("{}", a.combine(6)); // Combine<i32>  -> i32
    println!("{}", a.combine("x")); // Combine<&str> -> String

    println!("--- dyn with associated type");
    let mut ps: Vec<Box<dyn Producer<Output = u32>>> = vec![Box::new(Counter(0)), Box::new(Echo)];
    println!("{:?}", run_all(&mut ps));
    println!("{:?}", run_all(&mut ps));

    // Limitation: an associated const cannot (yet) be used as an array length
    // in generic code, e.g. `[u8; C::CAPACITY]` needs unstable features.
}


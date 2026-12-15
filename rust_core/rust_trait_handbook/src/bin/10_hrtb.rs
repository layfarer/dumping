//! Ch10: Higher-ranked trait bounds (HRTB), `for<'a>`
//!
//! A normal lifetime parameter is chosen by the CALLER:
//!     fn f<'x, F: Fn(&'x str)>(f: F)     // one fixed 'x for the whole call
//! An HRTB says the bound must hold for EVERY lifetime:
//!     fn f<F: for<'a> Fn(&'a str)>(f: F) // F works with any borrow
//! This matters when the function itself creates borrows with lifetimes
//! the caller cannot name (locals inside the body).
#![allow(dead_code)]

use std::ops::Add;

// ---------------------------------------------------------------------------
// 1. Fixed lifetime vs for<'a>
// ---------------------------------------------------------------------------
fn apply_fixed<'x, F>(f: F, data: &'x str) -> usize
where
    F: Fn(&'x str) -> usize,
{
    f(data)
}

// Does NOT compile: 'x is chosen by the caller and outlives the call, but
// `s` dies at the end of the function body.
//
// fn apply_fixed_local<'x, F: Fn(&'x str) -> usize>(f: F) {
//     let s = String::from("local");

fn apply_any<F>(f: F)
where
    F: for<'a> Fn(&'a str) -> usize,
{
    let s = String::from("hello");
    println!("outer local: {}", f(&s));
    {
        let t = String::from("world!");
        println!("inner local: {}", f(&t)); // different, shorter lifetime
    }
}

// ---------------------------------------------------------------------------
// 2. You usually don't write it: elision does it for you
// ---------------------------------------------------------------------------
// In `Fn`/`FnMut`/`FnOnce` sugar, elided lifetimes become HRTBs:
//     F: Fn(&str) -> usize   ==   F: for<'a> Fn(&'a str) -> usize
//     F: Fn(&str) -> &str    ==   F: for<'a> Fn(&'a str) -> &'a str
fn apply_sugar<F: Fn(&str) -> usize>(f: F) -> usize {
    let s = String::from("sugar");
    f(&s)
}

fn first_word<F>(f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str, // output borrows from input
{
    let line = String::from("hello brave world");
    f(&line).to_string()
}

// ---------------------------------------------------------------------------
// 3. Where you DO write it: bounds on references to a generic type
// ---------------------------------------------------------------------------
// "For any lifetime 'a, `&'a T + &'a T` works and returns T."
fn add_refs<T>(a: &T, b: &T) -> T
where
    for<'a> &'a T: Add<&'a T, Output = T>,
{
    a + b
}

// Same idea with a user-defined trait.
trait Describe {
    fn describe(&self) -> String;
}
impl Describe for &str {
    fn describe(&self) -> String {
        format!("str:{self}")
    }
}
impl Describe for &i32 {
    fn describe(&self) -> String {
        format!("i32:{self}")
    }
}

fn describe_both<T>(x: T) -> String
where
    for<'a> &'a T: Describe, // we only hold a temporary borrow of `x`
{
    let r = &x;
    r.describe()
}

// ---------------------------------------------------------------------------
// 4. HRTB in trait objects
// ---------------------------------------------------------------------------
// `Box<dyn Fn(&str) -> usize>` is also `Box<dyn for<'a> Fn(&'a str) -> usize>`.
fn make_len_fn() -> Box<dyn Fn(&str) -> usize> {
    Box::new(|s| s.len())
}

fn main() {
    println!("apply_fixed = {}", apply_fixed(|s| s.len(), "static str"));
    apply_any(|s| s.len());
    println!("apply_sugar = {}", apply_sugar(|s| s.len() * 2));
    println!(
        "first_word = {}",
        first_word(|s| s.split(' ').next().unwrap_or(""))
    );

    println!("add_refs = {}", add_refs(&2, &3));
    println!("add_refs = {}", add_refs(&1.5, &2.25));

    println!("{}", describe_both(7));

    println!("{}", make_len_fn()("four"));
}

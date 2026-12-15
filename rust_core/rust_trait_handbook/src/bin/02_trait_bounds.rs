//! Ch02: Trait bounds (generics + constraints)
//!
//! A trait bound says "this generic type must implement these traits".
//! The compiler checks bounds at compile time and then MONOMORPHIZES:
//! it generates a separate, fully optimized copy of the function for every
//! concrete type used (static dispatch, zero runtime cost).
#![allow(dead_code)]

use std::fmt::{Debug, Display};

// ---------------------------------------------------------------------------
// 1. Syntax variants (all equivalent in meaning)
// ---------------------------------------------------------------------------

// Inline bound.
fn show<T: Display>(x: T) -> String {
    format!("<{x}>")
}

// Multiple bounds joined by `+`.
fn show_both<T: Display + Debug>(x: T) -> String {
    format!("{x} / {x:?}")
}

// `where` clause: same thing, far more readable once bounds get long.
// It can also express bounds that inline syntax cannot (see section 4).
fn compare<T, U>(a: T, b: U) -> bool
where
    T: PartialEq<U> + Debug,
    U: Debug,
{
    println!("comparing {a:?} with {b:?}");
    a == b
}

// `impl Trait` in ARGUMENT position is sugar for an anonymous generic.
// Equivalent to `fn show_impl<T: Display>(x: T)`.
fn show_impl(x: impl Display) -> String {
    format!("[{x}]")
}

// ---------------------------------------------------------------------------
// 2. `impl Trait` in RETURN position
// ---------------------------------------------------------------------------
// The caller only knows "some Iterator<Item = u32>". The function picks ONE
// concrete type (here: a Filter adapter). Edition 2024 captures all in-scope
// lifetimes automatically in these return types.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

// If you need to return DIFFERENT concrete types depending on runtime
// conditions, `impl Trait` is not enough. Use a trait object instead.
fn pick(flag: bool) -> Box<dyn Iterator<Item = u32>> {
    if flag {
        Box::new(0..3)
    } else {
        Box::new([7, 8, 9].into_iter())
    }
}

// ---------------------------------------------------------------------------
// 3. Bounds on impl blocks: conditional methods
// ---------------------------------------------------------------------------
struct Pair<T> {
    a: T,
    b: T,
}

// Available for every T.
impl<T> Pair<T> {
    fn new(a: T, b: T) -> Self {
        Pair { a, b }
    }
}

// Only available when T can be compared AND printed.
// Prefer putting bounds on `impl` blocks instead of on the struct definition:
// a bound on the struct forces EVERY user of the struct to repeat it.
impl<T: PartialOrd + Display> Pair<T> {
    fn largest(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

// ---------------------------------------------------------------------------
// 4. Bounds on associated types (needs `where`)
// ---------------------------------------------------------------------------
fn sum_all<I>(items: I) -> i64
where
    I: IntoIterator,
    I::Item: Into<i64>, // bound on the ASSOCIATED type of I
{
    items.into_iter().map(|x| -> i64 { x.into() }).sum()
}

// ---------------------------------------------------------------------------
// 5. Implicit `Sized` bound and `?Sized`
// ---------------------------------------------------------------------------
// Every generic parameter silently gets `T: Sized`. Write `?Sized` to opt out
// so the function also accepts `str`, `[T]` and `dyn Trait` (behind a pointer).
fn byte_len<T: ?Sized + AsRef<[u8]>>(x: &T) -> usize {
    x.as_ref().len()
}

// ---------------------------------------------------------------------------
// 6. Bounds can imply other bounds (supertraits, see ch05)
// ---------------------------------------------------------------------------
// `Copy: Clone`, so `T: Copy` already gives you `.clone()`.
#[allow(clippy::clone_on_copy)]
fn dup<T: Copy>(x: T) -> (T, T) {
    (x, x.clone())
}

// ---------------------------------------------------------------------------
// 7. Lifetime bounds
// ---------------------------------------------------------------------------
// `T: 'static` does NOT mean "lives forever". It means "T contains no
// non-'static references". Owned types like String or i32 satisfy it.
fn takes_static<T: 'static + Debug>(x: T) {
    println!("owns its data: {x:?}");
}

fn main() {
    println!("{}", show(42));
    println!("{}", show_both("hi"));
    println!("{}", compare(String::from("hi"), "hi")); // String: PartialEq<&str>
    println!("{}", show_impl(3.5));

    println!("evens: {:?}", evens(10).collect::<Vec<_>>());
    println!("pick(true): {:?}", pick(true).collect::<Vec<_>>());
    println!("pick(false): {:?}", pick(false).collect::<Vec<_>>());

    let p = Pair::new(3, 9);
    println!("largest = {}", p.largest());
    // Pair<Vec<i32>> has `new` but NOT `largest` (Vec<i32> is not Display).

    println!("sum_all = {}", sum_all([1i32, 2, 3]));
    println!("sum_all = {}", sum_all(vec![10u8, 20]));

    println!("byte_len(str) = {}", byte_len("héllo")); // T = str (unsized)
    println!("byte_len(Vec) = {}", byte_len(&vec![1u8, 2, 3]));

    println!("dup = {:?}", dup(5));

    takes_static(String::from("owned"));
    let local = String::from("borrowed");
    // takes_static(&local); // error: `local` does not live long enough
    //                       // (&String is not 'static)
    let _ = &local;
}

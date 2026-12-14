//! Lesson 01: generic functions, structs, enums and `impl` blocks.
//!
//! A generic parameter is a "hole" that is filled with a type.
//! `T` is not "any type at runtime". It is one concrete type chosen at compile time.

use std::fmt::Display;

/// Without generics we would need `largest_i32`, `largest_char`, ...
///
/// The compiler type-checks this body once, using only what the bounds promise.
/// `PartialOrd` is what makes `>` legal here.
/// Returning `Option<&T>` avoids requiring `T: Copy` and handles empty slices.
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut iter = items.iter();
    let mut best = iter.next()?;
    for item in iter {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Two parameters let `x` and `y` have different types.
#[derive(Debug)]
struct Point<X, Y> {
    x: X,
    y: Y,
}

/// `impl<X, Y>` declares the parameters, `Point<X, Y>` uses them.
impl<X, Y> Point<X, Y> {
    /// A method may introduce its own parameters on top of the ones from `impl`.
    /// It takes `self` by value because the fields are moved into a new point.
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X, Y2> {
        Point { x: self.x, y: other.y }
    }
}

/// An `impl` for one instantiation: only `Point<f64, f64>` has this method.
impl Point<f64, f64> {
    fn distance_from_origin(&self) -> f64 {
        self.x.hypot(self.y)
    }
}

/// Generic enums are how `Option<T>` and `Result<T, E>` are defined in std.
enum Maybe<T> {
    Just(T),
    Nothing,
}

impl<T: Display> Maybe<T> {
    fn describe(&self) -> String {
        match self {
            Self::Just(value) => format!("Just({value})"),
            Self::Nothing => "Nothing".to_owned(),
        }
    }
}

fn main() {
    // `T` is inferred separately at every call site.
    println!("largest int : {:?}", largest(&[3, 9, 2]));
    println!("largest char: {:?}", largest(&['a', 'z', 'q']));
    println!("empty       : {:?}", largest::<u8>(&[]));

    let a = Point { x: 3.0, y: 4.0 };
    println!("distance    : {}", a.distance_from_origin());

    let mixed = a.mixup(Point { x: "ignored", y: 'c' });
    println!("mixup       : {mixed:?}");

    println!("{}", Maybe::Just(42).describe());
    // `Nothing` carries no value, so `T` must be written explicitly.
    println!("{}", Maybe::<i32>::Nothing.describe());
}


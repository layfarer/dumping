//! Ch09: Blanket impls and extension traits
//!
//! A blanket impl implements a trait for EVERY type satisfying some bound:
//!     impl<T: Bound> MyTrait for T { .. }
//! The std library uses them heavily:
//!     impl<T: Display + ?Sized> ToString for T
//!     impl<T, U: From<T>> Into<U> for T
//!     impl<I: Iterator> IntoIterator for I
#![allow(dead_code)]

use std::fmt::Debug;

// ---------------------------------------------------------------------------
// 1. Basic blanket impl
// ---------------------------------------------------------------------------
trait Describe {
    fn describe(&self) -> String;
}
impl<T: Debug> Describe for T {
    fn describe(&self) -> String {
        format!("<<{self:?}>>")
    }
}

// ---------------------------------------------------------------------------
// 2. Re-implementing `Into` to see how it works
// ---------------------------------------------------------------------------
// `From` is the one you implement, `Into` comes for free. That is why
// std recommends implementing `From` and never `Into`.
trait MyInto<T> {
    fn my_into(self) -> T;
}
impl<T, U> MyInto<U> for T
where
    U: From<T>,
{
    fn my_into(self) -> U {
        U::from(self)
    }
}

// ---------------------------------------------------------------------------
// 3. Extension trait: add methods to types you do not own
// ---------------------------------------------------------------------------
// Declare a trait with the new methods, then blanket-implement it so that it
// applies to every type that fits. The `itertools` crate is built this way.
trait IterExt: Iterator {
    fn collect_sorted(self) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        let mut v: Vec<Self::Item> = self.collect();
        v.sort();
        v
    }
}
// Empty body: all methods have defaults.
impl<I: Iterator> IterExt for I {}

// Extension trait on a concrete foreign type.
trait StrExt {
    fn shout(&self) -> String;
}
impl StrExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

// ---------------------------------------------------------------------------
// 4. Forwarding impls for &T and Box<T>
// ---------------------------------------------------------------------------
// Without these, `fn loud<S: Speak>(s: S)` would reject `&Dog` and `Box<Dog>`.
// `?Sized` lets the impls also cover `dyn Speak`.
trait Speak {
    fn speak(&self) -> String;
}
struct Dog;
impl Speak for Dog {
    fn speak(&self) -> String {
        "woof".into()
    }
}
impl<T: Speak + ?Sized> Speak for &T {
    fn speak(&self) -> String {
        (**self).speak()
    }
}
impl<T: Speak + ?Sized> Speak for Box<T> {
    fn speak(&self) -> String {
        (**self).speak()
    }
}

fn loud<S: Speak>(s: S) -> String {
    s.speak().to_uppercase()
}

// ---------------------------------------------------------------------------
// 5. Pitfall: a blanket impl blocks every other impl that could overlap
// ---------------------------------------------------------------------------
// With `impl<T: Debug> Describe for T` above, writing
// `impl Describe for MyDebugType {}` is a conflict (E0119).
// Design blanket impls last, and prefer extension traits with a narrow bound.

fn main() {
    println!("{}", 42.describe());
    println!("{}", "hi".describe());
    println!("{}", vec![1, 2].describe());

    let s: String = "abc".my_into();
    let big: i64 = 7i32.my_into();
    println!("{s} {big}");

    println!("{:?}", [3, 1, 2].into_iter().collect_sorted());
    println!("{:?}", "banana".chars().collect_sorted());
    println!("{}", "hello".shout());

    println!("{}", loud(Dog));
    println!("{}", loud(&Dog));
    println!("{}", loud(Box::new(Dog)));
    let dynamic: Box<dyn Speak> = Box::new(Dog);
    println!("{}", loud(dynamic)); // Box<dyn Speak> works because of `?Sized`
}


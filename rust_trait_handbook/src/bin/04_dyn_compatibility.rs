//! Ch04: Dyn compatibility (formerly "object safety")
//!
//! A trait is DYN COMPATIBLE if `dyn Trait` can exist. Because `dyn Trait`
//! erases the concrete type, the compiler must be able to build ONE vtable
//! whose entries can be called without knowing `Self`.
//!
//! Rules (a trait is dyn compatible only if ALL of these hold):
//!   1. It does not require `Self: Sized` (so `trait Foo: Sized` is out,
//!      and so are `Clone`, `Default`, `Copy`...).
//!   2. It has no associated consts.
//!   3. It has no generic associated types (GATs).
//!   4. Every method (not opted out) has a dispatchable receiver:
//!      `&self`, `&mut self`, `self: Box<Self>`, `Rc<Self>`, `Arc<Self>`,
//!      or `Pin<P>` of those.
//!   5. No method has its own type parameters (infinite vtable otherwise).
//!   6. `Self` does not appear in arguments or return types, except as receiver.
//!   7. No `async fn` and no `-> impl Trait` methods.
//!   8. All supertraits are dyn compatible too (`PartialEq<Self>` is not).
//!
//! Escape hatch: a method can opt out with `where Self: Sized`. It is then
//! removed from the vtable (not callable on `dyn`), but the trait stays dyn
//! compatible.
#![allow(dead_code)]

use std::fmt::Debug;

// ---------------------------------------------------------------------------
// 1. A dyn compatible trait with several opt-outs
// ---------------------------------------------------------------------------
trait Shape: Debug + ShapeClone {
    // OK: `&self` receiver, no generics, no `Self` in the signature.
    fn area(&self) -> f64;

    // OK: `self: Box<Self>` is a dispatchable receiver. It can be called on
    // `Box<dyn Shape>` and consumes the box.
    fn consume(self: Box<Self>) -> String {
        format!("consumed {:?} (area {:.2})", self, self.area())
    }

    // Generic method: would need a vtable slot per `T`. Opt out.
    fn describe<T: Debug>(&self, extra: T) -> String
    where
        Self: Sized,
    {
        format!("area={:.2} extra={extra:?}", self.area())
    }

    // Returns `Self`: unknown size behind `dyn`. Opt out.
    fn scaled(&self, k: f64) -> Self
    where
        Self: Sized;
}

#[derive(Debug, Clone)]
struct Circle(f64);
#[derive(Debug, Clone)]
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn scaled(&self, k: f64) -> Self {
        Circle(self.0 * k)
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn scaled(&self, k: f64) -> Self {
        Square(self.0 * k)
    }
}

// ---------------------------------------------------------------------------
// 2. Making `Box<dyn Shape>` cloneable (the "clone_box" pattern)
// ---------------------------------------------------------------------------
// `Clone` requires `Sized`, so `trait Shape: Clone` would kill dyn
// compatibility. Instead add a dyn compatible helper trait that returns a
// fresh Box, and implement `Clone` for the box itself.
trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}

// Blanket impl: every `T: Shape + Clone` automatically gets `clone_box`.
impl<T> ShapeClone for T
where
    T: 'static + Shape + Clone,
{
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

// Allowed by the orphan rule: `Box` is #[fundamental] and `dyn Shape` is local.
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

// ---------------------------------------------------------------------------
// 3. Examples that are NOT dyn compatible (uncomment to see the error)
// ---------------------------------------------------------------------------
// trait NoReceiver {
//     fn make() -> Self;               // no receiver, returns Self
// }
// trait SelfInArgs {
//     fn same(&self, other: Self);     // `Self` as argument type
// }
// trait Generic {
//     fn run<T>(&self, t: T);          // method-level type parameter
// }
// trait NeedsSized: Sized {}           // supertrait Sized
// trait HasConst {
//     const N: usize;                  // associated const
// }
// trait Eqish: PartialEq {}            // PartialEq<Self> mentions Self
//
// let _: Box<dyn NoReceiver>;          // error[E0038]: the trait is not dyn compatible

// ---------------------------------------------------------------------------
// 4. Generic TRAITS (not generic methods) are fine
// ---------------------------------------------------------------------------
trait Convert<T> {
    fn convert(&self) -> T;
}
impl Convert<String> for Circle {
    fn convert(&self) -> String {
        format!("circle r={}", self.0)
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];

    // Debug works on the trait object because `Debug` is a supertrait.
    println!("{shapes:?}");

    // Clone works thanks to the clone_box pattern.
    let copy = shapes.clone();
    println!("cloned {} shapes", copy.len());

    // `consume(self: Box<Self>)` is callable through `Box<dyn Shape>`.
    for s in copy {
        println!("{}", s.consume());
    }

    // Opted-out methods work on CONCRETE types only.
    let c = Circle(1.0);
    println!("{}", c.describe("hello"));
    println!("{:?}", c.scaled(3.0));
    // shapes[0].describe(1);   // error: `describe` requires `Self: Sized`
    // shapes[0].scaled(2.0);   // error: same reason

    // dyn with a generic trait: pick the parameter explicitly.
    let conv: Box<dyn Convert<String>> = Box::new(Circle(2.5));
    println!("{}", conv.convert());
}


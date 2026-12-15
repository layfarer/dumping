//! Lesson 08: subtyping and variance, plus `PhantomData`.
//!
//! `'long: 'short` reads "'long outlives 'short", so `&'long T` can be used
//! where `&'short T` is expected. Variance says how this propagates:
//!
//! | type          | in `'a`   | in `T`                             |
//! |---------------|-----------|------------------------------------|
//! | `&'a T`       | covariant | covariant                          |
//! | `&'a mut T`   | covariant | INVARIANT                          |
//! | `Cell<T>`     |           | invariant                          |
//! | `fn(T) -> U`  |           | contravariant in T, covariant in U |

use std::marker::PhantomData;

/// `'long: 'short` is an explicit outlives bound.
fn shorten<'short, 'long: 'short>(s: &'long str) -> &'short str {
    s
}

/// Invariance in action: `slot` has type `&mut &'a str`, so `value`
/// must live at least as long as `'a`. If `&mut T` were covariant in `T`,
/// we could store a short-lived reference into a long-lived slot.
fn overwrite<'a>(slot: &mut &'a str, value: &'a str) {
    *slot = value;
}

/// Phantom type parameter: `Id<User>` and `Id<Order>` share a layout
/// but cannot be mixed up. `PhantomData<fn() -> T>` stays covariant
/// and does not claim to own a `T`.
struct Id<T> {
    raw: u64,
    _kind: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    fn new(raw: u64) -> Self {
        Self { raw, _kind: PhantomData }
    }
}

struct User;
struct Order;

fn load_user(id: &Id<User>) {
    println!("loading user #{}", id.raw);
}

fn main() {
    let literal: &'static str = "static";
    let local = String::from("local");
    // Covariance lets `'static` shrink to match `local`.
    let pair: [&str; 2] = [shorten(literal), &local];
    println!("{pair:?}");

    let replacement = String::from("replacement");
    let mut slot: &str = "initial";
    println!("{slot}");
    // `replacement` must stay alive as long as `slot` is used.
    overwrite(&mut slot, &replacement);
    println!("{slot}");

    load_user(&Id::new(7));
    let order: Id<Order> = Id::new(9);
    println!("order #{}", order.raw);
    // `load_user(&order)` does not compile.
}

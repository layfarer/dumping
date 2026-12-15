//! Ch16: Trait design patterns
//!
//! 1. Sealed trait           : public trait that outsiders cannot implement
//! 2. Typestate              : encode a state machine in types, invalid transitions do not compile
//! 3. Trait for Fn           : let plain closures/functions act as trait objects
//! 4. Cross-type eq          : PartialEq between different types
//! 5. Static vs dyn strategy : same pattern, two dispatch styles
#![allow(dead_code)]

use std::marker::PhantomData;

// ---------------------------------------------------------------------------
// 1. Sealed trait
// ---------------------------------------------------------------------------
// `Format` is public, but its supertrait `Sealed` lives in a PRIVATE module.
// Downstream crates cannot name `Sealed`, therefore cannot implement `Format`.
// Benefit: you can add methods to `Format` later without breaking anyone.
mod sealed {
    pub trait Sealed {}
}

pub trait Format: sealed::Sealed {
    fn render(&self) -> String;
}

impl sealed::Sealed for i32 {}
impl Format for i32 {
    fn render(&self) -> String {
        format!("int:{self}")
    }
}
impl sealed::Sealed for bool {}
impl Format for bool {
    fn render(&self) -> String {
        format!("bool:{self}")
    }
}

// ---------------------------------------------------------------------------
// 2. Typestate with marker types
// ---------------------------------------------------------------------------
trait State {}
struct Open;
struct Closed;
impl State for Open {}
impl State for Closed {}

struct Door<S: State> {
    name: String,
    _state: PhantomData<S>,
}

// Methods exist only in the state where they make sense.
impl Door<Closed> {
    fn new(name: &str) -> Self {
        Door {
            name: name.into(),
            _state: PhantomData,
        }
    }
    fn open(self) -> Door<Open> {
        println!("{} opens", self.name);
        Door {
            name: self.name,
            _state: PhantomData,
        }
    }
}
impl Door<Open> {
    fn walk_through(&self) {
        println!("walking through {}", self.name);
    }
    fn close(self) -> Door<Closed> {
        println!("{} closes", self.name);
        Door {
            name: self.name,
            _state: PhantomData,
        }
    }
}
// Available in every state:
impl<S: State> Door<S> {
    fn name(&self) -> &str {
        &self.name
    }
}
// Door::<Closed>::new("x").walk_through();  // error: no method on Door<Closed>

// ---------------------------------------------------------------------------
// 3. Implementing a trait for every closure (blanket impl over Fn)
// ---------------------------------------------------------------------------
trait Handler {
    fn handle(&self, req: &str) -> String;
}

// Any `Fn(&str) -> String` is a Handler, including plain `fn` items.
impl<F> Handler for F
where
    F: Fn(&str) -> String,
{
    fn handle(&self, req: &str) -> String {
        self(req)
    }
}

// Structs can still implement Handler: `Fn*` traits are #[fundamental], so the
// compiler knows a local struct will never implement them (no overlap).
struct Static(&'static str);
impl Handler for Static {
    fn handle(&self, _req: &str) -> String {
        self.0.to_string()
    }
}

fn echo(req: &str) -> String {
    format!("echo {req}")
}

// ---------------------------------------------------------------------------
// 4. Cross-type PartialEq
// ---------------------------------------------------------------------------
struct Meters(f64);
struct Centimeters(f64);

impl PartialEq<Centimeters> for Meters {
    fn eq(&self, other: &Centimeters) -> bool {
        (self.0 * 100.0 - other.0).abs() < 1e-9
    }
}
// Symmetry is NOT automatic, add the reverse impl yourself if you want it.
impl PartialEq<Meters> for Centimeters {
    fn eq(&self, other: &Meters) -> bool {
        other == self
    }
}

// ---------------------------------------------------------------------------
// 5. Same strategy, static vs dynamic dispatch
// ---------------------------------------------------------------------------
trait Discount {
    fn apply(&self, price: f64) -> f64;
}
struct Percent(f64);
struct Flat(f64);
impl Discount for Percent {
    fn apply(&self, p: f64) -> f64 {
        p * (1.0 - self.0 / 100.0)
    }
}
impl Discount for Flat {
    fn apply(&self, p: f64) -> f64 {
        (p - self.0).max(0.0)
    }
}

// Static: strategy fixed at compile time, no allocation, inlinable.
struct CartStatic<D: Discount> {
    discount: D,
}
impl<D: Discount> CartStatic<D> {
    fn total(&self, price: f64) -> f64 {
        self.discount.apply(price)
    }
}

// Dynamic: strategy chosen at runtime (config, user input), may change later.
struct CartDyn {
    discount: Box<dyn Discount>,
}
impl CartDyn {
    fn total(&self, price: f64) -> f64 {
        self.discount.apply(price)
    }
}

fn main() {
    println!("--- sealed");
    println!("{} {}", 5.render(), true.render());
    // impl Format for String {} in ANOTHER crate: error, `Sealed` is private.

    println!("--- typestate");
    let door = Door::new("front");
    let door = door.open();
    door.walk_through();
    let door = door.close();
    println!("closed again: {}", door.name());

    println!("--- Handler for closures");
    let prefix = String::from(">>");
    let handlers: Vec<Box<dyn Handler>> = vec![
        Box::new(echo),                                   // fn item
        Box::new(move |r: &str| format!("{prefix} {r}")), // closure
        Box::new(Static("fixed reply")),                  // struct
    ];
    for h in &handlers {
        println!("{}", h.handle("ping"));
    }

    println!("--- cross-type eq");
    println!(
        "{} {}",
        Meters(1.5) == Centimeters(150.0),
        Centimeters(10.0) == Meters(1.0)
    );

    println!("--- strategy");
    let s = CartStatic {
        discount: Percent(10.0),
    };
    let d = CartDyn {
        discount: Box::new(Flat(15.0)),
    };
    println!("{:.2} {:.2}", s.total(100.0), d.total(100.0));
}

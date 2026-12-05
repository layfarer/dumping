//! Ch01: Trait basics
//!
//! A trait is a named set of method signatures (a "contract"). Any type can
//! promise to fulfil the contract by writing `impl Trait for Type`.
//! Think "interface" from other languages, but with extra powers that the
//! next lessons will unlock (generics, blanket impls, associated types...).
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 1. Declaring a trait
// ---------------------------------------------------------------------------
trait Animal {
    // Required method: every implementor MUST provide a body.
    fn name(&self) -> String;

    // Provided (default) method: implementors MAY override it.
    // A default body can call other methods of the same trait.
    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }

    // Associated function: no `self` receiver, so it is called on the type,
    // like a static method: `Dog::kingdom()`.
    fn kingdom() -> &'static str {
        "Animalia"
    }
}

struct Dog;
struct Cat {
    lives: u8,
}

// ---------------------------------------------------------------------------
// 2. Implementing a trait for a type
// ---------------------------------------------------------------------------
impl Animal for Dog {
    fn name(&self) -> String {
        "Dog".to_string()
    }
    // Override the default.
    fn speak(&self) -> String {
        "Woof!".to_string()
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        format!("Cat({} lives)", self.lives)
    }
    // `speak` is not overridden, so the default body is used.
}

// ---------------------------------------------------------------------------
// 3. Implementing your own trait for foreign types
// ---------------------------------------------------------------------------
// Allowed because the TRAIT is local to this crate (see Ch08, orphan rule).
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the integer {self}")
    }
}

// `str` is unsized, but a trait can still be implemented for it.
impl Describe for str {
    fn describe(&self) -> String {
        format!("a string slice of {} bytes", self.len())
    }
}

// Conditional impl: Vec<T> is Describe only if T is Describe.
impl<T: Describe> Describe for Vec<T> {
    fn describe(&self) -> String {
        let parts: Vec<String> = self.iter().map(|x| x.describe()).collect();
        format!("[{}]", parts.join(", "))
    }
}

impl<T: Describe> Describe for Option<T> {
    fn describe(&self) -> String {
        match self {
            Some(x) => format!("Some({})", x.describe()),
            None => "nothing".to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// 4. A trait must be IN SCOPE to call its methods
// ---------------------------------------------------------------------------
mod shapes {
    pub trait Area {
        fn area(&self) -> f64;
    }
    pub struct Square(pub f64);
    impl Area for Square {
        fn area(&self) -> f64 {
            self.0 * self.0
        }
    }
}
// Remove this `use` and `sq.area()` fails with E0599 "no method named `area`
// found ... items from traits can only be used if the trait is in scope".
use shapes::{Area, Square};

// ---------------------------------------------------------------------------
// 5. Receiver kinds: &self, &mut self, self
// ---------------------------------------------------------------------------
trait Counter {
    fn get(&self) -> u32; // shared borrow: read only
    fn incr(&mut self); // exclusive borrow: mutate
    fn finish(self) -> u32; // takes ownership: value is consumed
}

struct Simple(u32);
impl Counter for Simple {
    fn get(&self) -> u32 {
        self.0
    }
    fn incr(&mut self) {
        self.0 += 1;
    }
    fn finish(self) -> u32 {
        self.0
    }
}

// ---------------------------------------------------------------------------
// 6. #[derive] = compiler-generated impls for common std traits
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, PartialEq, Default)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    println!("--- 1/2. declare + implement");
    let dog = Dog;
    let cat = Cat { lives: 9 };
    println!("{}", dog.speak());
    println!("{}", cat.speak()); // default body
    println!("{} / {}", Dog::kingdom(), <Cat as Animal>::kingdom());

    println!("--- 3. impl for foreign types");
    println!("{}", 7.describe());
    println!("{}", "hello".describe());
    println!("{}", vec![1, 2, 3].describe());
    println!("{}", Some(5).describe());
    println!("{}", None::<i32>.describe());

    println!("--- 4. trait in scope");
    let sq = Square(3.0);
    println!("area = {}", sq.area());

    println!("--- 5. receivers");
    let mut c = Simple(0);
    c.incr();
    c.incr();
    println!("get = {}", c.get());
    println!("finish = {}", c.finish());
    // println!("{}", c.get()); // error[E0382]: `c` was moved by `finish(self)`

    println!("--- 6. derive");
    let p = Point { x: 1, ..Default::default() };
    println!("{:?} == clone? {}", p, p == p.clone());
}


//! Ch05: Supertraits
//!
//! `trait Sub: Super` means "any type implementing `Sub` must ALSO implement
//! `Super`". It is exactly a bound on `Self`:
//!     trait Sub: Super { .. }   ==   trait Sub where Self: Super { .. }
//!
//! It is NOT OOP inheritance:
//!   - no data or implementation is inherited,
//!   - `impl Sub for X` does NOT write `Super`'s methods for you,
//!   - you must write a separate `impl Super for X`.
//!
//! What you gain:
//!   - default methods in `Sub` may call `Super` methods,
//!   - generic code with `T: Sub` may call `Super` methods without repeating the bound,
//!   - `dyn Sub` can be upcast to `dyn Super` (stable since Rust 1.86).
#![allow(dead_code)]

use std::fmt::{self, Debug, Display};

trait Person {
    fn name(&self) -> String;
}

// Multiple supertraits joined with `+`.
trait Student: Person + Display {
    fn school(&self) -> String;

    // Default method can use `name()` (from Person) and `{}` (from Display).
    fn intro(&self) -> String {
        format!("{} [{}] studies at {}", self.name(), self, self.school())
    }
}

trait Employee: Person {
    fn company(&self) -> String;
}

// ---------------------------------------------------------------------------
// Diamond shape: Student and Employee share the supertrait Person.
// A type implements Person ONCE, there is no "diamond problem" in Rust.
// ---------------------------------------------------------------------------
// Convenient "trait alias" via blanket impl (real trait aliases are unstable).
trait WorkingStudent: Student + Employee {
    fn summary(&self) -> String {
        format!("{} studies at {} and works at {}", self.name(), self.school(), self.company())
    }
}
impl<T: Student + Employee> WorkingStudent for T {}

struct Alice;

impl Display for Alice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Alice#1")
    }
}
impl Person for Alice {
    fn name(&self) -> String {
        "Alice".into()
    }
}
impl Student for Alice {
    fn school(&self) -> String {
        "NUS".into()
    }
}
impl Employee for Alice {
    fn company(&self) -> String {
        "Acme".into()
    }
}
// If you delete `impl Person for Alice`, the compiler rejects
// `impl Student for Alice` with E0277: `Alice: Person` is not satisfied.

// ---------------------------------------------------------------------------
// Using supertrait bounds in generics
// ---------------------------------------------------------------------------
// `T: Student` already implies `T: Person + Display`. No need to repeat them.
fn greet<T: Student>(t: &T) -> String {
    format!("Hello {} ({})", t.name(), t) // `name()` from Person, `{}` from Display
}

// ---------------------------------------------------------------------------
// Trait upcasting (stable since Rust 1.86)
// ---------------------------------------------------------------------------
fn as_person(s: &dyn Student) -> &dyn Person {
    s // implicit coercion &dyn Student -> &dyn Person
}
fn as_display(s: &dyn Student) -> &dyn Display {
    s // works for ANY supertrait, even from std
}

// ---------------------------------------------------------------------------
// Common real-world supertrait bundles
// ---------------------------------------------------------------------------
// "Everything a task/entity needs to be shared across threads and stored."
trait Entity: Debug + Send + Sync + 'static {
    fn id(&self) -> u64;
}

#[derive(Debug)]
struct User(u64);
impl Entity for User {
    fn id(&self) -> u64 {
        self.0
    }
}

fn main() {
    let alice = Alice;
    println!("{}", alice.intro());
    println!("{}", greet(&alice));
    println!("{}", alice.summary());

    println!("--- upcasting");
    let s: &dyn Student = &alice;
    println!("person: {}", as_person(s).name());
    println!("display: {}", as_display(s));

    // Box upcasting works too (moves the box).
    let boxed: Box<dyn Student> = Box::new(Alice);
    let person: Box<dyn Person> = boxed;
    println!("boxed person: {}", person.name());

    println!("--- Entity bundle");
    let entities: Vec<Box<dyn Entity>> = vec![Box::new(User(1)), Box::new(User(2))];
    for e in &entities {
        println!("{:?} id={}", e, e.id()); // Debug comes from the supertrait
    }
    // `Send + Sync` supertraits mean Box<dyn Entity> can be sent to threads.
    std::thread::spawn(move || println!("in thread: {}", entities.len()))
        .join()
        .unwrap();
}


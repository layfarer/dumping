//! Ch13: Marker traits, auto traits, unsafe traits
//!
//! Marker traits have no methods. They only carry a PROMISE the compiler uses
//! when type checking:
//!   Sized  : size known at compile time (implicit bound on every generic)
//!   Copy   : duplicating bits is a valid copy (no ownership transfer)
//!   Send   : value may be MOVED to another thread
//!   Sync   : `&T` may be SHARED between threads  (T: Sync  <=>  &T: Send)
//!   Unpin  : value may be moved after being pinned
//!   Eq     : `==` is a full equivalence relation (see ch11)
//!
//! Auto traits (Send, Sync, Unpin, UnwindSafe, RefUnwindSafe) are implemented
//! AUTOMATICALLY for a struct when all its fields implement them. You opt out
//! by containing a !Send/!Sync field (Rc, raw pointers, Cell for Sync).
#![allow(dead_code)]

use std::any::Any;
use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

// ---------------------------------------------------------------------------
// 1. Compile-time assertions with trait bounds
// ---------------------------------------------------------------------------
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

struct Plain {
    n: i32,
    s: String,
}
struct HasRc(Rc<i32>);
struct HasCell(Cell<i32>);

// ---------------------------------------------------------------------------
// 2. `unsafe impl Send`: you promise what the compiler cannot verify
// ---------------------------------------------------------------------------
// Raw pointers are !Send, so this wrapper is !Send by default.
struct RawBox(*mut i32);

// SAFETY: RawBox uniquely owns the allocation and nobody else aliases it,
// so moving it to another thread is fine.
unsafe impl Send for RawBox {}

impl RawBox {
    // Taking `self` by value makes a closure capture the WHOLE RawBox
    // (Rust 2021+ closures capture disjoint fields, so using `raw.0` directly
    // would capture only the !Send pointer field).
    fn into_inner(self) -> *mut i32 {
        self.0
    }
}

// ---------------------------------------------------------------------------
// 3. `unsafe trait`: the TRAIT has a contract the compiler cannot check
// ---------------------------------------------------------------------------
// Implementors must write `unsafe impl`, acknowledging the contract.
/// # Safety
/// `zeroed()` must return a value for which the all-zero bit pattern is valid.
unsafe trait ZeroInit {
    fn zeroed() -> Self;
}
// SAFETY: 0 is a valid u32.
unsafe impl ZeroInit for u32 {
    fn zeroed() -> Self {
        0
    }
}

// ---------------------------------------------------------------------------
// 4. PhantomData + marker traits = zero-cost type-level units
// ---------------------------------------------------------------------------
trait Unit {
    const SUFFIX: &'static str;
}
struct Km;
struct Mile;
impl Unit for Km {
    const SUFFIX: &'static str = "km";
}
impl Unit for Mile {
    const SUFFIX: &'static str = "mi";
}

// `U` is never stored, PhantomData<U> tells the compiler we "own" one.
struct Distance<U: Unit> {
    value: f64,
    _unit: PhantomData<U>,
}
impl<U: Unit> Distance<U> {
    fn new(value: f64) -> Self {
        Distance {
            value,
            _unit: PhantomData,
        }
    }
    fn show(&self) -> String {
        format!("{}{}", self.value, U::SUFFIX)
    }
}
// Distance<Km> and Distance<Mile> are different types: mixing them is a
// compile error, with no runtime overhead.

// ---------------------------------------------------------------------------
// 5. `Any`: runtime type identity and downcasting
// ---------------------------------------------------------------------------
trait Component: Any {}
struct Health(u32);
struct Name(String);
impl Component for Health {}
impl Component for Name {}

// ---------------------------------------------------------------------------
// 6. `'static` bound recap
// ---------------------------------------------------------------------------
fn takes_static<T: 'static>(_: T) {}

fn main() {
    println!("--- auto traits");
    assert_send::<Plain>();
    assert_sync::<Plain>();
    assert_send::<Arc<Mutex<i32>>>();
    // assert_send::<HasRc>();   // error: `Rc<i32>` cannot be sent between threads safely
    // assert_sync::<HasCell>(); // error: `Cell<i32>` cannot be shared between threads safely
    assert_send::<HasCell>(); // Cell is Send (but !Sync)
    println!("Plain is Send + Sync, HasRc is !Send, HasCell is Send + !Sync");

    println!("--- Send in practice");
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || *c.lock().unwrap() += 1)
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", counter.lock().unwrap());

    println!("--- unsafe impl Send");
    let raw = RawBox(Box::into_raw(Box::new(41)));
    let h = thread::spawn(move || {
        let ptr = raw.into_inner();
        // SAFETY: `ptr` came from Box::into_raw and is used exactly once here.
        unsafe {
            *ptr += 1;
            let v = *ptr;
            drop(Box::from_raw(ptr));
            v
        }
    });
    println!("thread returned {}", h.join().unwrap());

    println!("--- unsafe trait");
    println!("{}", u32::zeroed());

    println!("--- PhantomData units");
    let a: Distance<Km> = Distance::new(5.0);
    let b: Distance<Mile> = Distance::new(3.1);
    println!("{} {}", a.show(), b.show());
    // let _ = a.value + b.value; // fine: raw f64s
    // fn takes_km(_: Distance<Km>) {}  takes_km(b);  // error: expected Km, found Mile

    println!("--- Any / downcast");
    let comps: Vec<Box<dyn Component>> = vec![Box::new(Health(90)), Box::new(Name("hero".into()))];
    for c in &comps {
        // Trait upcasting (1.86+): &dyn Component -> &dyn Any, no `as_any()` boilerplate.
        let any: &dyn Any = &**c;
        if let Some(h) = any.downcast_ref::<Health>() {
            println!("health = {}", h.0);
        } else if let Some(n) = any.downcast_ref::<Name>() {
            println!("name = {}", n.0);
        }
    }

    println!("--- 'static");
    takes_static(String::from("owned is 'static"));
    let local = 5;
    // takes_static(&local); // error: `local` does not live long enough
    let _ = local;
}

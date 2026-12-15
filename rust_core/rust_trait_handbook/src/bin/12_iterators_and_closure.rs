//! Ch12: Iterator-family traits and closure traits
//!
//! Iterator       : produces items via `next()`. ~70 adapters come for free.
//! IntoIterator   : "can be turned into an iterator", powers `for` loops.
//! FromIterator   : powers `.collect()`.
//! Extend         : powers `.extend(..)`.
//! Fn/FnMut/FnOnce: traits implemented automatically by closures.
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 1. Implement Iterator: only `next` is required
// ---------------------------------------------------------------------------
struct Fib {
    a: u64,
    b: u64,
}
impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        self.a = self.b;
        self.b += r;
        Some(r) // infinite iterator: callers use take(), take_while(), ...
    }
}

// ---------------------------------------------------------------------------
// 2. A collection that supports for-loops in all three ways
// ---------------------------------------------------------------------------
struct Bag<T>(Vec<T>);

// `for x in bag`        -> consumes the bag, yields T
impl<T> IntoIterator for Bag<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
// `for x in &bag`       -> yields &T
impl<'a, T> IntoIterator for &'a Bag<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
// `for x in &mut bag`   -> yields &mut T
impl<'a, T> IntoIterator for &'a mut Bag<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}
// `.collect::<Bag<_>>()`
impl<T> FromIterator<T> for Bag<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        Bag(it.into_iter().collect())
    }
}
// `bag.extend(..)`
impl<T> Extend<T> for Bag<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        self.0.extend(it);
    }
}

// Accepting `impl IntoIterator` makes an API work with Vec, arrays, ranges, Bag...
fn total<I: IntoIterator<Item = i32>>(items: I) -> i32 {
    items.into_iter().sum()
}

// ---------------------------------------------------------------------------
// 3. Closure traits: Fn, FnMut, FnOnce
// ---------------------------------------------------------------------------
// They form a chain of SUPERTRAITS:  Fn: FnMut: FnOnce
//   FnOnce : may consume captured values, can be called once
//   FnMut  : may mutate captured values, can be called many times
//   Fn     : only reads captured values, can be called many times, even shared
// Accept the WEAKEST bound you need (FnOnce) to allow the most closures.
fn call_once(f: impl FnOnce() -> String) -> String {
    f()
}
fn call_mut(mut f: impl FnMut()) {
    f();
    f();
}
fn call_fn(f: impl Fn(i32) -> i32) -> i32 {
    f(1) + f(2)
}

// Returning closures: `impl Fn` for one concrete closure, Box<dyn Fn> for many.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // `move` copies n into the closure
}
fn make_op(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        "double" => Box::new(|x| x * 2),
        "negate" => Box::new(|x| -x),
        _ => Box::new(|x| x),
    }
}

// Storing a closure in a struct: make the struct generic over `F`.
struct Cache<F: Fn(u32) -> u32> {
    compute: F,
    last: Option<(u32, u32)>,
}
impl<F: Fn(u32) -> u32> Cache<F> {
    fn new(compute: F) -> Self {
        Cache {
            compute,
            last: None,
        }
    }
    fn get(&mut self, k: u32) -> u32 {
        if let Some((key, val)) = self.last
            && key == k
        {
            return val;
        }
        let v = (self.compute)(k);
        self.last = Some((k, v));
        v
    }
}

fn main() {
    println!("--- Iterator");
    let fibs: Vec<u64> = Fib { a: 0, b: 1 }.take(10).collect();
    println!("{fibs:?}");
    let even_sum: u64 = Fib { a: 0, b: 1 }
        .take_while(|&x| x < 100)
        .filter(|x| x % 2 == 0)
        .sum();
    println!("even fib sum < 100 = {even_sum}");

    println!("--- IntoIterator / FromIterator / Extend");
    let mut bag: Bag<i32> = (1..=3).collect();
    bag.extend([4, 5]);
    for x in &mut bag {
        *x *= 10;
    }
    for x in &bag {
        print!("{x} ");
    }
    println!();
    println!("total(&bag copy) = {}", total(bag.0.clone()));
    println!("total(bag) = {}", total(bag)); // consumes

    println!("--- closures");
    let owned = String::from("moved in");
    println!("{}", call_once(move || owned)); // consumes `owned`: FnOnce only

    let mut count = 0;
    call_mut(|| count += 1); // mutates: FnMut
    println!("count = {count}");

    let k = 10;
    println!("{}", call_fn(|x| x * k)); // only reads: Fn

    let add5 = make_adder(5);
    println!("{} {}", add5(1), make_op("double")(21));

    let mut cache = Cache::new(|x| {
        println!("  computing {x}");
        x * x
    });
    println!("{} {} {}", cache.get(4), cache.get(4), cache.get(5));
}

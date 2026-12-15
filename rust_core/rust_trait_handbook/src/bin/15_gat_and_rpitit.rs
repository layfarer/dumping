//! Ch15: Generic associated types (GAT) and `impl Trait` in traits (RPITIT)
//!
//! GAT    : an associated type that has its OWN generic parameters (lifetimes or
//!          types). Stable since Rust 1.65. Classic use: lending iterators.
//! RPITIT : `-> impl Trait` as the return type of a trait method.
//!          Stable since Rust 1.75.
//!
//! Both make a trait NOT dyn compatible (ch04).
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 1. Why std::iter::Iterator cannot lend
// ---------------------------------------------------------------------------
// `Iterator::Item` is fixed per impl and cannot borrow from `&mut self`:
//     fn next(&mut self) -> Option<Self::Item>
// so an iterator over overlapping `&mut` windows is impossible with it.
// A GAT lets `Item` depend on the lifetime of the `&mut self` borrow:
trait LendingIterator {
    type Item<'a>
    where
        Self: 'a; // required: the borrow can't outlive Self

    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

// Overlapping mutable windows over a slice.
struct WindowsMut<'t, T> {
    slice: &'t mut [T],
    start: usize,
    size: usize,
}

impl<'t, T> LendingIterator for WindowsMut<'t, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next<'a>(&'a mut self) -> Option<&'a mut [T]> {
        let end = self.start + self.size;
        if end > self.slice.len() {
            return None;
        }
        let window = &mut self.slice[self.start..end];
        self.start += 1;
        Some(window)
    }
}

// Known limitation: a bound such as `for<'a> L::Item<'a>: Debug` (HRTB over a
// GAT, see ch10) currently makes the compiler require `L: 'static`
// ("due to a current limitation of the type system"). So generic helpers over
// lending iterators are awkward today. Keep the consumer code concrete, or
// give the helper a dedicated trait instead of a `where` bound on the GAT.

// ---------------------------------------------------------------------------
// 2. GAT with a TYPE parameter: a family of containers
// ---------------------------------------------------------------------------
trait Family {
    type Of<T>;
    fn wrap<T>(value: T) -> Self::Of<T>;
}
struct VecFamily;
struct OptionFamily;
impl Family for VecFamily {
    type Of<T> = Vec<T>;
    fn wrap<T>(value: T) -> Vec<T> {
        vec![value]
    }
}
impl Family for OptionFamily {
    type Of<T> = Option<T>;
    fn wrap<T>(value: T) -> Option<T> {
        Some(value)
    }
}

// ---------------------------------------------------------------------------
// 3. RPITIT: `-> impl Trait` in a trait method
// ---------------------------------------------------------------------------
trait Store {
    // Each implementor picks its own concrete iterator type, no Box needed.
    // Edition 2024: the returned type automatically captures `&self`'s lifetime.
    fn items(&self) -> impl Iterator<Item = &String>;

    // Default methods can build on it.
    fn count_long(&self, min: usize) -> usize {
        self.items().filter(|s| s.len() >= min).count()
    }
}

struct VecStore(Vec<String>);
impl Store for VecStore {
    fn items(&self) -> impl Iterator<Item = &String> {
        self.0.iter() // slice::Iter
    }
}

struct Reversed(Vec<String>);
impl Store for Reversed {
    fn items(&self) -> impl Iterator<Item = &String> {
        self.0.iter().rev() // a different concrete type: Rev<Iter>
    }
}

fn first_item<S: Store>(s: &S) -> Option<&String> {
    s.items().next()
}

fn main() {
    println!("--- lending iterator (GAT)");
    let mut data = [1, 2, 3, 4, 5];
    let mut w = WindowsMut {
        slice: &mut data,
        start: 0,
        size: 3,
    };
    while let Some(win) = w.next() {
        win[0] += win[2]; // mutate through the window
        println!("window = {win:?}");
    }
    println!("data after = {data:?}");

    println!("--- type-parameter GAT");
    let v: <VecFamily as Family>::Of<i32> = VecFamily::wrap(7);
    let o: <OptionFamily as Family>::Of<&str> = OptionFamily::wrap("x");
    println!("{v:?} {o:?}");

    println!("--- RPITIT");
    let a = VecStore(vec!["aa".into(), "bbbb".into()]);
    let b = Reversed(vec!["aa".into(), "bbbb".into()]);
    println!("{:?} {:?}", first_item(&a), first_item(&b));
    println!("{} {}", a.count_long(3), b.count_long(1));
}

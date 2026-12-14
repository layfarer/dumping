//! Lesson 09: higher-ranked trait bounds (HRTB), `for<'a>`.
//!
//! `fn f<'a, F: Fn(&'a str)>`     : the CALLER picks one `'a`.
//! `fn f<F: for<'a> Fn(&'a str)>` : `F` must work for EVERY `'a`,
//! including borrows of locals created inside `f`.

/// The `String` is local, so no caller-chosen lifetime could describe it.
fn apply_to_local<F>(f: F) -> usize
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local = String::from("  padded  ");
    f(&local).len()
}

/// Storing a higher-ranked closure in a struct.
/// `Fn(&str) -> bool` is sugar for `for<'a> Fn(&'a str) -> bool`.
struct Filter<P: Fn(&str) -> bool> {
    predicate: P,
}

impl<P: Fn(&str) -> bool> Filter<P> {
    fn count(&self, input: &str) -> usize {
        input.split(',').filter(|part| (self.predicate)(part)).count()
    }
}

/// A closure factory. The closure captures `min` by value through `move`.
fn longer_than(min: usize) -> impl Fn(&str) -> bool {
    move |s| s.len() > min
}

/// A plain `fn` item like this one is naturally higher-ranked.
fn trim(s: &str) -> &str {
    s.trim()
}

fn main() {
    println!("len = {}", apply_to_local(trim));

    // A closure written directly at the call site gets its signature from
    // the bound. Binding it to a `let` first often fails to infer this.
    println!("len = {}", apply_to_local(|s| &s[..3]));

    let filter = Filter { predicate: longer_than(2) };
    println!("count = {}", filter.count("a,abc,ab,abcd"));
}

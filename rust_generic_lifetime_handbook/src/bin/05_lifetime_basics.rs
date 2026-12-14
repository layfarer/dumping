//! Lesson 05: what a lifetime is, annotations and elision.
//!
//! A lifetime is a region of code where a borrow must stay valid.
//! Annotations never make a value live longer. They only DESCRIBE how
//! input and output borrows are related, so the compiler can check callers.

/// Read it as: "the result is valid only while BOTH inputs are still borrowed".
/// `'a` fits inside the overlap of the two argument borrows.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Only `haystack` flows into the result, so `needle` does not get `'h`.
/// Over-constraining with a single lifetime would reject valid callers.
fn line_with<'h>(haystack: &'h str, needle: &str) -> Option<&'h str> {
    haystack.lines().find(|line| line.contains(needle))
}

/// Elision rules (applied to `fn` signatures):
/// 1. Each elided input lifetime gets its own parameter.
/// 2. If there is exactly one input lifetime, outputs use it.
/// 3. If there is `&self` or `&mut self`, outputs use the lifetime of `self`.
///
/// Rule 2 applies here: `fn first_word<'a>(s: &'a str) -> &'a str`.
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn main() {
    let outer = String::from("a fairly long string");
    {
        let inner = String::from("short");
        let result = longest(&outer, &inner);
        // Fine: both `outer` and `inner` are alive here.
        println!("longest = {result}");
    }
    // `result` could not escape that block because `inner` is dropped there.

    let text = String::from("alpha\nbeta gamma\ndelta");
    let found = {
        let needle = String::from("gam");
        line_with(&text, &needle)
        // `needle` dies here and `found` is still usable.
    };
    println!("found = {found:?}");

    println!("first word = {}", first_word(&text));

    // Non-lexical lifetimes (NLL): a borrow ends at its LAST USE,
    // not at the closing brace.
    let mut v = vec![1, 2, 3];
    let head = &v[0];
    println!("head = {head}"); // last use of `head`
    v.push(4); // therefore a mutable borrow is allowed now
    println!("v = {v:?}");
}

//! 05: modern idiomatic Rust (1.90+, edition 2024).
//!
//! Std keeps adding small helpers that replace common `if` / `match` boilerplate.
//! Each task shows the "classic" version first, then the modern one.
//! Approximate stabilization versions are noted in comments.

macro_rules! show {
    ($label:expr, $a:expr, $b:expr) => {
        println!("{:<24}: {:?} vs {:?}", $label, $a, $b)
    };
}

// ---------- 1. bool::then_some: `if cond { Some(v) } else { None }` ----------

fn label_if_equal_classic(a: i32, b: i32) -> Option<&'static str> {
    if a == b { Some("same") } else { None }
}

fn label_if_equal_modern(a: i32, b: i32) -> Option<&'static str> {
    // `then_some` takes an already computed value (cheap, always evaluated).
    (a == b).then_some("same")
}

// ---------- 2. bool::then: lazy version, the closure only runs when true ----------

fn safe_div_classic(a: u32, b: u32) -> Option<u32> {
    if b != 0 { Some(a / b) } else { None }
}

fn safe_div_modern(a: u32, b: u32) -> Option<u32> {
    // Must be lazy here: `then_some(a / b)` would evaluate `a / b` first and panic on b == 0.
    (b != 0).then(|| a / b)
}

// ---------- 3. Option::is_some_and (1.70): match that returns false for None ----------

fn is_adult_classic(age: Option<u32>) -> bool {
    match age {
        Some(a) => a >= 18,
        None => false,
    }
}

fn is_adult_modern(age: Option<u32>) -> bool {
    age.is_some_and(|a| a >= 18)
}

// ---------- 4. Option::is_none_or (1.82): match that returns true for None ----------

fn within_limit_classic(limit: Option<u32>, n: u32) -> bool {
    match limit {
        Some(l) => n <= l,
        None => true,
    }
}

fn within_limit_modern(limit: Option<u32>, n: u32) -> bool {
    // "No limit set" means "always OK". `is_none_or` states that directly.
    limit.is_none_or(|l| n <= l)
}

// ---------- 5. Result::is_ok_and (1.70) ----------

fn is_even_str_classic(s: &str) -> bool {
    if let Ok(n) = s.parse::<i32>() {
        n % 2 == 0
    } else {
        false
    }
}

fn is_even_str_modern(s: &str) -> bool {
    s.parse::<i32>().is_ok_and(|n| n % 2 == 0)
}

// ---------- 6. let-else (1.65): early return when a pattern does not match ----------

fn first_word_len_classic(s: &str) -> usize {
    let first = match s.split_whitespace().next() {
        Some(w) => w,
        None => return 0,
    };
    first.len()
}

fn first_word_len_modern(s: &str) -> usize {
    // The happy path stays at the top indentation level.
    let Some(first) = s.split_whitespace().next() else {
        return 0;
    };
    first.len()
}

// ---------- 7. matches!: a match that only returns true / false ----------

fn is_vowel_classic(c: char) -> bool {
    match c {
        'a' | 'e' | 'i' | 'o' | 'u' => true,
        _ => false,
    }
}

fn is_vowel_modern(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

// ---------- 8. Option::zip: combine two Options ----------

fn add_opt_classic(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x + y),
        _ => None,
    }
}

fn add_opt_modern(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    a.zip(b).map(|(x, y)| x + y)
}

// ---------- 9. map_or and ok_or_else ----------

fn name_len_classic(name: Option<&str>) -> usize {
    if let Some(n) = name { n.len() } else { 0 }
}

fn name_len_modern(name: Option<&str>) -> usize {
    name.map_or(0, str::len)
}

fn require_port_classic(p: Option<u16>) -> Result<u16, String> {
    match p {
        Some(p) => Ok(p),
        None => Err("missing port".to_string()),
    }
}

fn require_port_modern(p: Option<u16>) -> Result<u16, String> {
    // The error is built lazily, only on the None path.
    p.ok_or_else(|| "missing port".to_string())
}

// ---------- 10. Option::as_deref: Option<String> -> Option<&str> ----------

fn greet_classic(name: &Option<String>) -> &str {
    match name {
        Some(n) => n.as_str(),
        None => "guest",
    }
}

fn greet_modern(name: &Option<String>) -> &str {
    // Real code would usually take `Option<&str>`, this signature just shows `as_deref`.
    name.as_deref().unwrap_or("guest")
}

// ---------- 11. Vec::pop_if (1.86) and Option::take_if (1.80) ----------

fn pop_if_even_classic(v: &mut Vec<i32>) -> Option<i32> {
    if let Some(&last) = v.last()
        && last % 2 == 0
    {
        v.pop()
    } else {
        None
    }
}

fn pop_if_even_modern(v: &mut Vec<i32>) -> Option<i32> {
    v.pop_if(|x| *x % 2 == 0)
}

fn take_if_big_classic(slot: &mut Option<u32>) -> Option<u32> {
    if slot.is_some_and(|v| v > 10) {
        slot.take()
    } else {
        None
    }
}

fn take_if_big_modern(slot: &mut Option<u32>) -> Option<u32> {
    slot.take_if(|v| *v > 10)
}

// ---------- 12. slice::is_sorted (1.82) and slice::chunk_by (1.77) ----------

fn is_sorted_classic(nums: &[i32]) -> bool {
    for i in 1..nums.len() {
        if nums[i - 1] > nums[i] {
            return false;
        }
    }
    true
}

fn is_sorted_modern(nums: &[i32]) -> bool {
    nums.is_sorted()
}

// Count groups of consecutive equal values, e.g. [1, 1, 2, 2, 2, 1] -> 3.
fn count_runs_classic(nums: &[i32]) -> usize {
    if nums.is_empty() {
        return 0;
    }
    let mut runs = 1;
    for i in 1..nums.len() {
        if nums[i] != nums[i - 1] {
            runs += 1;
        }
    }
    runs
}

fn count_runs_modern(nums: &[i32]) -> usize {
    nums.chunk_by(|a, b| a == b).count()
}

// ---------- 13. std::array::from_fn: build an array without `mut` + index loop ----------

fn squares_classic() -> [u32; 5] {
    let mut a = [0; 5];
    for i in 0..5 {
        a[i] = (i * i) as u32;
    }
    a
}

fn squares_modern() -> [u32; 5] {
    std::array::from_fn(|i| (i * i) as u32)
}

// ---------- 14. Integer helpers: div_ceil (1.73) and abs_diff (1.60) ----------

fn pages_classic(items: u32, per_page: u32) -> u32 {
    (items + per_page - 1) / per_page
}

fn pages_modern(items: u32, per_page: u32) -> u32 {
    // Also avoids the overflow hidden in `items + per_page - 1`.
    items.div_ceil(per_page)
}

fn distance_classic(a: u32, b: u32) -> u32 {
    if a > b { a - b } else { b - a }
}

fn distance_modern(a: u32, b: u32) -> u32 {
    a.abs_diff(b)
}

fn main() {
    show!(
        "then_some",
        label_if_equal_classic(3, 3),
        label_if_equal_modern(3, 3)
    );
    show!(
        "then (lazy)",
        safe_div_classic(10, 0),
        safe_div_modern(10, 0)
    );
    show!(
        "is_some_and",
        is_adult_classic(Some(20)),
        is_adult_modern(Some(20))
    );
    show!(
        "is_none_or",
        within_limit_classic(None, 99),
        within_limit_modern(None, 99)
    );
    show!(
        "is_ok_and",
        is_even_str_classic("42"),
        is_even_str_modern("42")
    );
    show!(
        "let-else",
        first_word_len_classic("hello world"),
        first_word_len_modern("hello world")
    );
    show!("matches!", is_vowel_classic('e'), is_vowel_modern('e'));
    show!(
        "zip",
        add_opt_classic(Some(1), Some(2)),
        add_opt_modern(Some(1), Some(2))
    );
    show!(
        "map_or",
        name_len_classic(Some("Long")),
        name_len_modern(Some("Long"))
    );
    show!(
        "ok_or_else",
        require_port_classic(None),
        require_port_modern(None)
    );
    show!("as_deref", greet_classic(&None), greet_modern(&None));

    let mut v1 = vec![1, 2, 4];
    let mut v2 = v1.clone();
    show!(
        "pop_if",
        pop_if_even_classic(&mut v1),
        pop_if_even_modern(&mut v2)
    );

    let mut s1 = Some(42);
    let mut s2 = Some(42);
    show!(
        "take_if",
        take_if_big_classic(&mut s1),
        take_if_big_modern(&mut s2)
    );

    show!(
        "is_sorted",
        is_sorted_classic(&[1, 2, 2, 3]),
        is_sorted_modern(&[1, 2, 2, 3])
    );
    show!(
        "chunk_by",
        count_runs_classic(&[1, 1, 2, 2, 2, 1]),
        count_runs_modern(&[1, 1, 2, 2, 2, 1])
    );
    show!("array::from_fn", squares_classic(), squares_modern());
    show!("div_ceil", pages_classic(21, 10), pages_modern(21, 10));
    show!("abs_diff", distance_classic(3, 10), distance_modern(3, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_helpers_agree() {
        assert_eq!(label_if_equal_classic(1, 1), label_if_equal_modern(1, 1));
        assert_eq!(label_if_equal_classic(1, 2), label_if_equal_modern(1, 2));
        for (a, b) in [(10, 2), (10, 0), (0, 5)] {
            assert_eq!(safe_div_classic(a, b), safe_div_modern(a, b));
        }
    }

    #[test]
    fn predicate_helpers_agree() {
        for age in [None, Some(5), Some(18), Some(30)] {
            assert_eq!(is_adult_classic(age), is_adult_modern(age));
        }
        for limit in [None, Some(5), Some(10)] {
            assert_eq!(
                within_limit_classic(limit, 7),
                within_limit_modern(limit, 7)
            );
        }
        for s in ["42", "7", "abc", "", "-4"] {
            assert_eq!(is_even_str_classic(s), is_even_str_modern(s));
        }
        for c in ['a', 'b', 'u', 'z'] {
            assert_eq!(is_vowel_classic(c), is_vowel_modern(c));
        }
    }

    #[test]
    fn option_helpers_agree() {
        for s in ["", "   ", "hello world", "  x y"] {
            assert_eq!(first_word_len_classic(s), first_word_len_modern(s));
        }
        for (a, b) in [
            (Some(1), Some(2)),
            (Some(1), None),
            (None, Some(2)),
            (None, None),
        ] {
            assert_eq!(add_opt_classic(a, b), add_opt_modern(a, b));
        }
        for name in [None, Some("Long")] {
            assert_eq!(name_len_classic(name), name_len_modern(name));
        }
        for p in [None, Some(8080)] {
            assert_eq!(require_port_classic(p), require_port_modern(p));
        }
        for name in [None, Some("Long".to_string())] {
            assert_eq!(greet_classic(&name), greet_modern(&name));
        }
    }

    #[test]
    fn pop_if_and_take_if_agree() {
        for base in [vec![], vec![1], vec![1, 2], vec![2, 3]] {
            let (mut a, mut b) = (base.clone(), base);
            assert_eq!(pop_if_even_classic(&mut a), pop_if_even_modern(&mut b));
            assert_eq!(a, b);
        }
        for base in [None, Some(5), Some(42)] {
            let (mut a, mut b) = (base, base);
            assert_eq!(take_if_big_classic(&mut a), take_if_big_modern(&mut b));
            assert_eq!(a, b);
        }
    }

    #[test]
    fn slice_and_array_helpers_agree() {
        for nums in [
            &[][..],
            &[1],
            &[1, 2, 2, 3],
            &[3, 2, 1],
            &[1, 1, 2, 2, 2, 1],
        ] {
            assert_eq!(is_sorted_classic(nums), is_sorted_modern(nums));
            assert_eq!(count_runs_classic(nums), count_runs_modern(nums));
        }
        assert_eq!(squares_classic(), squares_modern());
    }

    #[test]
    fn integer_helpers_agree() {
        for (items, per_page) in [(0, 10), (1, 10), (10, 10), (21, 10)] {
            assert_eq!(
                pages_classic(items, per_page),
                pages_modern(items, per_page)
            );
        }
        for (a, b) in [(3, 10), (10, 3), (5, 5)] {
            assert_eq!(distance_classic(a, b), distance_modern(a, b));
        }
    }
}

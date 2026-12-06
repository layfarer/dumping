//! 02: `fold`, `scan`, `try_fold`, `max_by_key`.
//!
//! These adaptors replace the classic "mutable accumulator outside the loop" pattern.

use std::collections::HashMap;

// ---------- Task 1: word frequency ----------

fn word_freq_imperative(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    map
}

fn word_freq_functional(text: &str) -> HashMap<String, usize> {
    // `fold` threads the accumulator through the pipeline explicitly.
    // Note: mutating `acc` inside the closure is still local mutation.
    // This is pragmatic functional style, the mutation never escapes the closure.
    text.split_whitespace()
        .map(str::to_lowercase)
        .fold(HashMap::new(), |mut acc, w| {
            *acc.entry(w).or_insert(0) += 1;
            acc
        })
}

// ---------- Task 2: running total (prefix sums) ----------

fn running_total_imperative(nums: &[i32]) -> Vec<i32> {
    let mut total = 0;
    let mut out = Vec::with_capacity(nums.len());
    for &n in nums {
        total += n;
        out.push(total);
    }
    out
}

fn running_total_functional(nums: &[i32]) -> Vec<i32> {
    // `scan` is `fold` that also emits every intermediate state.
    nums.iter()
        .scan(0, |total, &n| {
            *total += n;
            Some(*total)
        })
        .collect()
}

// ---------- Task 3: longest word (last one wins on ties) ----------

fn longest_word_imperative<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<&str> = None;
    for &w in words {
        match best {
            Some(b) if b.len() > w.len() => {}
            _ => best = Some(w),
        }
    }
    best
}

fn longest_word_functional<'a>(words: &[&'a str]) -> Option<&'a str> {
    // `max_by_key` replaces: Option tracker + comparison + reassignment.
    words.iter().copied().max_by_key(|w| w.len())
}

// ---------- Task 4: overflow-safe sum ----------

fn checked_sum_imperative(nums: &[i32]) -> Option<i32> {
    let mut total: i32 = 0;
    for &n in nums {
        total = total.checked_add(n)?;
    }
    Some(total)
}

fn checked_sum_functional(nums: &[i32]) -> Option<i32> {
    // `try_fold` is `fold` that short-circuits on None (or Err).
    nums.iter().try_fold(0i32, |acc, &n| acc.checked_add(n))
}

fn main() {
    let text = "the quick brown fox jumps over The lazy dog the end";
    let mut a: Vec<_> = word_freq_imperative(text).into_iter().collect();
    let mut b: Vec<_> = word_freq_functional(text).into_iter().collect();
    a.sort();
    b.sort();
    println!("word freq (imperative): {a:?}");
    println!("word freq (functional): {b:?}");

    let nums = [1, 2, 3, 4, 5];
    println!(
        "running total: {:?} vs {:?}",
        running_total_imperative(&nums),
        running_total_functional(&nums)
    );

    let words = ["a", "bbb", "cc", "ddd"];
    println!(
        "longest word : {:?} vs {:?}",
        longest_word_imperative(&words),
        longest_word_functional(&words)
    );

    let big = [i32::MAX, 1];
    println!(
        "checked sum  : {:?} vs {:?}",
        checked_sum_imperative(&big),
        checked_sum_functional(&big)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_freq_agrees() {
        let text = "a B b A a c";
        assert_eq!(word_freq_imperative(text), word_freq_functional(text));
    }

    #[test]
    fn running_total_agrees() {
        for nums in [&[][..], &[5], &[1, -2, 3, -4]] {
            assert_eq!(
                running_total_imperative(nums),
                running_total_functional(nums)
            );
        }
    }

    #[test]
    fn longest_word_agrees() {
        for words in [&[][..], &["a"], &["a", "bb", "cc"], &["xyz", "ab"]] {
            assert_eq!(
                longest_word_imperative(words),
                longest_word_functional(words)
            );
        }
    }

    #[test]
    fn checked_sum_agrees() {
        assert_eq!(
            checked_sum_imperative(&[1, 2, 3]),
            checked_sum_functional(&[1, 2, 3])
        );
        assert_eq!(checked_sum_imperative(&[i32::MAX, 1]), None);
        assert_eq!(checked_sum_functional(&[i32::MAX, 1]), None);
    }
}

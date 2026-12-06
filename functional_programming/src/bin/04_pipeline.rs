//! 04: nested loops, index loops, lazy sequences, function composition.

// ---------- Task 1: all pairs (i, j) with 1 <= i < j <= n ----------

fn pairs_imperative(n: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for i in 1..=n {
        for j in (i + 1)..=n {
            out.push((i, j));
        }
    }
    out
}

fn pairs_functional(n: u32) -> Vec<(u32, u32)> {
    // Nested loops become `flat_map` over an inner `map`.
    // `move` is needed so the inner closure copies `i`.
    (1..=n)
        .flat_map(|i| ((i + 1)..=n).map(move |j| (i, j)))
        .collect()
}

// ---------- Task 2: count how many times the value increases ----------

fn count_increases_imperative(nums: &[i32]) -> usize {
    let mut count = 0;
    for i in 1..nums.len() {
        if nums[i] > nums[i - 1] {
            count += 1;
        }
    }
    count
}

fn count_increases_functional(nums: &[i32]) -> usize {
    // `windows(2)` removes manual indexing (and the off-by-one risk).
    nums.windows(2).filter(|w| w[1] > w[0]).count()
}

// ---------- Task 3: dot product ----------

fn dot_imperative(a: &[f64], b: &[f64]) -> f64 {
    let mut sum = 0.0;
    for i in 0..a.len().min(b.len()) {
        sum += a[i] * b[i];
    }
    sum
}

fn dot_functional(a: &[f64], b: &[f64]) -> f64 {
    // `zip` stops at the shorter slice, so no bounds math needed.
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// ---------- Task 4: Collatz sequence length (including start and 1) ----------

fn collatz_len_imperative(n: u64) -> usize {
    let mut x = n;
    let mut len = 1;
    while x != 1 {
        x = if x % 2 == 0 { x / 2 } else { 3 * x + 1 };
        len += 1;
    }
    len
}

fn collatz_len_functional(n: u64) -> usize {
    // `successors` generates a lazy sequence from a seed and a "next" function.
    std::iter::successors(Some(n), |&x| match x {
        1 => None,
        x if x % 2 == 0 => Some(x / 2),
        x => Some(3 * x + 1),
    })
    .count()
}

// ---------- Task 5: function composition ----------

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn apply_all(x: i32, steps: &[Box<dyn Fn(i32) -> i32>]) -> i32 {
    // A list of functions folded over a value is a runtime-built pipeline.
    steps.iter().fold(x, |acc, f| f(acc))
}

fn main() {
    println!("pairs(4)       : {:?}", pairs_functional(4));
    println!(
        "increases      : {} vs {}",
        count_increases_imperative(&[1, 3, 2, 4, 5]),
        count_increases_functional(&[1, 3, 2, 4, 5])
    );
    println!(
        "dot            : {} vs {}",
        dot_imperative(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]),
        dot_functional(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0])
    );
    println!(
        "collatz_len(6) : {} vs {}",
        collatz_len_imperative(6),
        collatz_len_functional(6)
    );

    let add_one_then_double = compose(|x: i32| x + 1, |x| x * 2);
    println!("compose(3)     : {}", add_one_then_double(3));

    let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(|x| x - 3),
    ];
    println!("apply_all(3)   : {}", apply_all(3, &steps));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_agree() {
        for n in 0..8 {
            assert_eq!(pairs_imperative(n), pairs_functional(n));
        }
    }

    #[test]
    fn count_increases_agrees() {
        for nums in [&[][..], &[1], &[1, 3, 2, 4, 5], &[5, 4, 3]] {
            assert_eq!(
                count_increases_imperative(nums),
                count_increases_functional(nums)
            );
        }
    }

    #[test]
    fn dot_agrees() {
        let a = [1.0, 2.0, 3.0];
        let b = [4.0, 5.0];
        assert_eq!(dot_imperative(&a, &b), dot_functional(&a, &b));
    }

    #[test]
    fn collatz_agrees() {
        for n in 1..50 {
            assert_eq!(collatz_len_imperative(n), collatz_len_functional(n));
        }
        assert_eq!(collatz_len_functional(6), 9);
    }

    #[test]
    fn compose_and_apply_all() {
        let f = compose(|x: i32| x + 1, |x| x * 2);
        assert_eq!(f(3), 8);
        let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x + 1), Box::new(|x| x * 2)];
        assert_eq!(apply_all(3, &steps), 8);
    }
}

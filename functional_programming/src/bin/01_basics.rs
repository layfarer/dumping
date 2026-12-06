//! 01: basic iterator adaptors.
//!
//! Each task is solved twice: once with `for` + `mut` state (imperative),
//! once with an iterator chain (functional). Tests prove both are equivalent.

// ---------- Task 1: sum of squares of even numbers ----------

fn sum_even_squares_imperative(nums: &[i32]) -> i32 {
    let mut total = 0;
    for &n in nums {
        if n % 2 == 0 {
            total += n * n;
        }
    }
    total
}

fn sum_even_squares_functional(nums: &[i32]) -> i32 {
    // filter -> map -> sum replaces: loop + if + accumulator.
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

// ---------- Task 2: first negative number ----------

fn first_negative_imperative(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n < 0 {
            return Some(n);
        }
    }
    None
}

fn first_negative_functional(nums: &[i32]) -> Option<i32> {
    // `find` replaces: loop + early return + trailing None.
    nums.iter().copied().find(|&n| n < 0)
}

// ---------- Task 3: are all numbers positive? ----------

fn all_positive_imperative(nums: &[i32]) -> bool {
    let mut ok = true;
    for &n in nums {
        if n <= 0 {
            ok = false;
            break;
        }
    }
    ok
}

fn all_positive_functional(nums: &[i32]) -> bool {
    // `all` replaces: boolean flag + break. `any` is its mirror image.
    nums.iter().all(|&n| n > 0)
}

// ---------- Task 4: join numbers with commas ----------

fn csv_imperative(nums: &[i32]) -> String {
    let mut out = String::new();
    for (i, n) in nums.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&n.to_string());
    }
    out
}

fn csv_functional(nums: &[i32]) -> String {
    // map + collect + join removes the "is this the first element?" special case.
    nums.iter()
        .map(i32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

// ---------- Task 5: split into evens and odds ----------

fn split_even_odd_imperative(nums: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut evens = Vec::new();
    let mut odds = Vec::new();
    for &n in nums {
        if n % 2 == 0 {
            evens.push(n);
        } else {
            odds.push(n);
        }
    }
    (evens, odds)
}

fn split_even_odd_functional(nums: &[i32]) -> (Vec<i32>, Vec<i32>) {
    // `partition` builds both collections in one pass, no `mut` in sight.
    nums.iter().copied().partition(|n| n % 2 == 0)
}

fn main() {
    let nums = [3, -1, 4, 1, -5, 9, 2, 6];

    println!(
        "sum even squares : {} vs {}",
        sum_even_squares_imperative(&nums),
        sum_even_squares_functional(&nums)
    );
    println!(
        "first negative   : {:?} vs {:?}",
        first_negative_imperative(&nums),
        first_negative_functional(&nums)
    );
    println!(
        "all positive     : {} vs {}",
        all_positive_imperative(&nums),
        all_positive_functional(&nums)
    );
    println!(
        "csv              : {} vs {}",
        csv_imperative(&nums),
        csv_functional(&nums)
    );
    println!(
        "split even/odd   : {:?} vs {:?}",
        split_even_odd_imperative(&nums),
        split_even_odd_functional(&nums)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: [&[i32]; 4] = [&[], &[1], &[3, -1, 4, 1, -5, 9, 2, 6], &[2, 4, 6]];

    #[test]
    fn both_styles_agree() {
        for nums in CASES {
            assert_eq!(
                sum_even_squares_imperative(nums),
                sum_even_squares_functional(nums)
            );
            assert_eq!(
                first_negative_imperative(nums),
                first_negative_functional(nums)
            );
            assert_eq!(all_positive_imperative(nums), all_positive_functional(nums));
            assert_eq!(csv_imperative(nums), csv_functional(nums));
            assert_eq!(
                split_even_odd_imperative(nums),
                split_even_odd_functional(nums)
            );
        }
    }
}

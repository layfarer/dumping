/// Phép gộp associative kèm identity.
pub trait Monoid {
    /// Kiểu phần tử.
    type Value: Clone;
    /// Phần tử đơn vị.
    fn identity() -> Self::Value;
    /// Gộp hai giá trị, giữ thứ tự trái và phải.
    fn combine(a: &Self::Value, b: &Self::Value) -> Self::Value;
}

/// Tổng.
pub struct Sum;
/// Giá trị nhỏ nhất.
pub struct Min;
/// Giá trị lớn nhất.
pub struct Max;
/// Ước chung lớn nhất.
pub struct Gcd;

impl Monoid for Sum {
    type Value = i64;
    fn identity() -> i64 {
        0
    }
    fn combine(a: &i64, b: &i64) -> i64 {
        a + b
    }
}

impl Monoid for Min {
    type Value = i64;
    fn identity() -> i64 {
        i64::MAX
    }
    fn combine(a: &i64, b: &i64) -> i64 {
        *a.min(b)
    }
}

impl Monoid for Max {
    type Value = i64;
    fn identity() -> i64 {
        i64::MIN
    }
    fn combine(a: &i64, b: &i64) -> i64 {
        *a.max(b)
    }
}

impl Monoid for Gcd {
    type Value = u64;
    fn identity() -> u64 {
        0
    }
    fn combine(a: &u64, b: &u64) -> u64 {
        let (mut a, mut b) = (*a, *b);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
}

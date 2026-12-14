//! Lesson 04: associated types vs generic traits, and const generics.
//!
//! Generic trait `Trait<T>`: a type may implement it MANY times (one per `T`).
//! Associated type `type Out`: a type implements it ONCE and picks `Out`.

use std::ops::{Add, Mul};

trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}

struct Stack<T>(Vec<T>);

impl<T> Container for Stack<T> {
    type Item = T;
    fn first(&self) -> Option<&T> {
        self.0.first()
    }
}

/// Generic trait: `Meters` can be converted into several target types.
trait ConvertTo<T> {
    fn convert(&self) -> T;
}

struct Meters(f64);

impl ConvertTo<f64> for Meters {
    fn convert(&self) -> f64 {
        self.0
    }
}

impl ConvertTo<String> for Meters {
    fn convert(&self) -> String {
        format!("{}m", self.0)
    }
}

/// Const generics: a VALUE as a generic parameter.
/// `Matrix<2, 3>` and `Matrix<3, 2>` are different types.
#[derive(Debug, Clone, Copy)]
struct Matrix<const R: usize, const C: usize>([[i64; C]; R]);

/// Dimension mismatch is a compile error, not a runtime panic:
/// only `R x K` times `K x C` exists.
impl<const R: usize, const K: usize, const C: usize> Mul<Matrix<K, C>> for Matrix<R, K> {
    type Output = Matrix<R, C>;

    fn mul(self, rhs: Matrix<K, C>) -> Self::Output {
        Matrix(std::array::from_fn(|r| {
            std::array::from_fn(|c| (0..K).map(|k| self.0[r][k] * rhs.0[k][c]).sum())
        }))
    }
}

/// Bounds may mention associated types: `T + T` must produce a `T` again.
fn sum_all<T, const N: usize>(values: [T; N]) -> T
where
    T: Add<Output = T> + Default,
{
    values.into_iter().fold(T::default(), Add::add)
}

fn main() {
    let stack = Stack(vec!['x', 'y']);
    println!("first = {:?}", stack.first());

    let d = Meters(5.0);
    // The annotation selects which impl of `ConvertTo<T>` is used.
    let number: f64 = d.convert();
    let text: String = d.convert();
    println!("{number} / {text}");

    let a = Matrix([[1, 2, 3], [4, 5, 6]]);
    let b = Matrix([[7, 8], [9, 10], [11, 12]]);
    println!("a * b = {:?}", a * b);
    // `a * a` does not compile: a 2x3 cannot multiply a 2x3.

    println!("sum = {}", sum_all([1.5, 2.0, 3.0]));
}

//! Enum layout and niche optimization.

use std::num::NonZero;

macro_rules! sizes {
    ($($t:ty),+ $(,)?) => {
        $(println!("{:<24} {}", stringify!($t), size_of::<$t>());)+
    };
}

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Empty,
}

fn main() {
    sizes!(
        u32,
        Option<u32>,
        NonZero<u32>,
        Option<NonZero<u32>>,
        bool,
        Option<bool>,
        char,
        Option<char>,
        Box<u64>,
        Option<Box<u64>>,
        Shape,
        Option<Shape>,
    );
}

//! Size, alignment, padding and field order.

use std::mem::offset_of;

use memory_layout::{CacheLine, Ordered, Reordered};

macro_rules! show {
    ($t:ty) => {
        println!(
            "{:<10} size={:<3} align={:<3} a@{} b@{} c@{}",
            stringify!($t),
            size_of::<$t>(),
            align_of::<$t>(),
            offset_of!($t, a),
            offset_of!($t, b),
            offset_of!($t, c),
        )
    };
}

fn main() {
    show!(Ordered);
    show!(Reordered);
    println!("CacheLine  size={}", size_of::<CacheLine>());
}

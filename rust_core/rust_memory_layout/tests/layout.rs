use std::num::NonZero;

use memory_layout::{CacheLine, Reordered};

#[test]
fn guaranteed_niches() {
    assert_eq!(size_of::<Option<Box<u64>>>(), size_of::<Box<u64>>());
    assert_eq!(size_of::<Option<NonZero<u32>>>(), size_of::<u32>());
}

#[test]
fn fat_pointers_are_two_words() {
    let word = size_of::<usize>();
    assert_eq!(size_of::<&[u8]>(), 2 * word);
    assert_eq!(size_of::<&dyn Send>(), 2 * word);
}

#[test]
fn size_is_a_multiple_of_alignment() {
    assert_eq!(size_of::<Reordered>() % align_of::<Reordered>(), 0);
    assert_eq!(size_of::<CacheLine>(), 64);
}

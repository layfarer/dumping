fn main() {
    assert_eq!(i8::MIN.wrapping_add(-1), i8::MAX);
    assert_eq!((-100_i8).wrapping_add(-100), 56);

    // Explicit alternatives that behave the same in debug and release
    assert_eq!((-100_i8).checked_add(-100), None);
    assert_eq!((-100_i8).saturating_add(-100), i8::MIN);
    assert_eq!((-100_i8).overflowing_add(-100), (56, true));
}



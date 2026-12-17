fn main() {
    assert_eq!((-6.25_f32).to_bits(), 0xC0C8_0000);

    // 0.1 and 0.2 have no exact binary representation
    assert_ne!(0.1_f64 + 0.2, 0.3);

    // Addition is not associative
    assert_eq!((3.14_f64 + 1e20) - 1e20, 0.0);
    assert_eq!(3.14_f64 + (1e20 - 1e20), 3.14);

    // f32 has only 24 bits of precision: 2^24 + 1 is not representable
    assert_eq!(16_777_216.0_f32 + 1.0, 16_777_216.0);

    // NaN is not equal to anything, including itself
    assert!(f32::NAN != f32::NAN);

    // Positive and negative zero compare equal but have different bits
    assert_eq!(0.0_f32, -0.0);
    assert_ne!(0.0_f32.to_bits(), (-0.0_f32).to_bits());
}

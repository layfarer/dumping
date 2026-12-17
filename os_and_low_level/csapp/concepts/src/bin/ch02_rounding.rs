fn main() {
    // Integer division truncates toward zero; remainder takes the dividend's sign
    assert_eq!((-7 / 2, -7 % 2), (-3, -1));

    // Euclidean division keeps the remainder non-negative
    assert_eq!((-7_i32).div_euclid(2), -4);
    assert_eq!((-7_i32).rem_euclid(2), 1);
    assert_eq!((-7_i32).div_euclid(-2), 4); // not the same as floor division

    // Ceiling division (stable for unsigned integers)
    assert_eq!(7_u32.div_ceil(2), 4);

    // Arithmetic right shift rounds toward negative infinity
    assert_eq!(-7 >> 1, -4);

    // Add a bias to negative values so that shift rounds toward zero
    let (x, k) = (-7_i32, 1);
    assert_eq!((x + ((x >> 31) & ((1 << k) - 1))) >> k, -3);

    // The only overflowing division; `/` panics here even in release
    assert_eq!(i32::MIN.checked_div(-1), None);

    // Float to integer with `as`: truncates, saturates, and maps NaN to 0
    assert_eq!(-2.9_f64 as i32, -2);
    assert_eq!(300.7_f64 as u8, 255);
    assert_eq!(f64::NAN as i32, 0);

    // Explicit float rounding modes
    let y = -2.5_f64;
    assert_eq!(y.trunc(), -2.0); // toward zero
    assert_eq!(y.floor(), -3.0); // toward negative infinity
    assert_eq!(y.ceil(), -2.0); // toward positive infinity
    assert_eq!(y.round(), -3.0); // ties away from zero
    assert_eq!(y.round_ties_even(), -2.0); // ties to even

    // Integer to float uses round-to-nearest, ties to even
    assert_eq!(16_777_217_i32 as f32, 16_777_216.0);
    assert_eq!(16_777_219_i32 as f32, 16_777_220.0);
}

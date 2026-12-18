//! `~x` (C) is `!x` (Rust). logical `!x` (C) is `lnot(x)` (Rust helper)
#![allow(unused)]

fn lnot(x: i32) -> i32 {
    i32::from(x == 0)
}

fn bit_xor(x: i32, y: i32) -> i32 {
    x ^ y
}

fn tmin() -> i32 {
    i32::MIN
}

fn is_tmax_std(x: i32) -> i32 {
    i32::from(x == i32::MAX)
}

fn all_odd_bits(x: i32) -> i32 {
    const ODD_BITS: u32 = 0xAAAA_AAAA;
    i32::from(x.cast_unsigned() & ODD_BITS == ODD_BITS)
}

fn negate(x: i32) -> i32 {
    x.wrapping_neg()
}

fn how_many_bits(x: i32) -> i32 {
    let magnitude = if x < 0 { !x } else { x }.cast_unsigned();
    (i32::BITS + 1 - magnitude.leading_zeros()).cast_signed()
}

fn float_scale2(uf: u32) -> u32 {
    let f = f32::from_bits(uf);
    if f.is_nan() { uf } else { (f * 2.0).to_bits() }
}

fn float_to_int(uf: u32) -> i32 {
    let f = f32::from_bits(uf);
    if (-2_147_483_648.0..2_147_483_648.0).contains(&f) {
        f as i32 // truncate toward 0
    } else {
        i32::MIN
    }
}

fn float_power2(x: i32) -> u32 {
    (2f64.powi(x.clamp(-200, 200)) as f32).to_bits()
}

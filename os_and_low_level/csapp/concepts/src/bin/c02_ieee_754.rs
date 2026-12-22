fn dissect(x: f32) {
    let bits = x.to_bits();
    let sign = bits >> 31; // 1 bit
    let exp = (bits >> 23) & 0xFF; // 8 bits, biased by 127
    let frac = bits & 0x7F_FFFF; // 23 bits

    let s = if sign == 0 { 1.0 } else { -1.0 };
    let f = f64::from(frac) / f64::from(1_u32 << 23);

    let (kind, value) = match (exp, frac) {
        // Denormalized: no implicit leading 1, exponent fixed at -126
        (0, _) => ("denormalized", s * f * 2_f64.powi(-126)),
        (255, 0) => ("infinity", s * f64::INFINITY),
        (255, _) => ("NaN", f64::NAN),
        // Normalized: implicit leading 1, exponent = exp - 127
        _ => (
            "normalized",
            s * (1.0 + f) * 2_f64.powi(exp.cast_signed() - 127),
        ),
    };

    println!("{x:e}: {sign} {exp:08b} {frac:023b}  {kind}, value = {value:e}");
}

fn main() {
    [
        -6.25,
        1.0,
        0.1, // not exact: the fraction is a rounded repeating pattern
        -0.0,
        f32::from_bits(1), // smallest positive denormal
        f32::MIN_POSITIVE, // smallest positive normal
        f32::INFINITY,
        f32::NAN,
    ]
    .into_iter()
    .for_each(dissect);
}

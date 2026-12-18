//! `as`: preserve numeric value.
//! `to_bits`, `cast`: preserve bit sequence.
//!
//! `as`:
//!     - float -> int: truncate to 0, saturate if out of range. NaN -> 0
//!     - int -> int (same width): keep bits (two's complement)
//!     - small int -> big int: sign-extend (signed) or zero-extend (unsigned)
//!     - big int -> small int: truncate MSB
//!
//! `to_bits()`: preview bits of a float

fn float_bits_manual(f: f32) -> u32 {
    // SAFETY: f32 and u32 have the same size and every bit pattern is valid for u32.
    unsafe { std::mem::transmute::<f32, u32>(f) }
}

fn float_bits_std(f: f32) -> u32 {
    f.to_bits()
}

fn signed_to_unsigned_manual(x: i32) -> u32 {
    // Works, but the intent is not explicit.
    x as u32
}

fn signed_to_unsigned_std(x: i32) -> u32 {
    // Only changes signedness, the compiler rejects other type changes.
    x.cast_unsigned()
}

fn main() {
    let f = 1.5f32;

    // `as` converts the VALUE (truncates toward zero).
    println!("as:      {}", f as u32); // 1
    // `to_bits` exposes the BITS.
    println!("to_bits: {:#x}", f.to_bits()); // 0x3fc00000
    assert_eq!(float_bits_manual(f), float_bits_std(f));

    // Same width int -> int keeps the bits, so -1 becomes u32::MAX.
    let x = -1i32;
    println!("as:            {}", x as u32); // 4294967295
    println!("cast_unsigned: {}", x.cast_unsigned()); // 4294967295
    assert_eq!(signed_to_unsigned_manual(x), signed_to_unsigned_std(x));

    // Float -> int saturates, NaN -> 0.
    println!("{}", 1e20f32 as i32); // 2147483647
    println!("{}", f32::NAN as i32); // 0

    // Pointer cast: same address, different pointee type.
    let p: *const f32 = &f;
    let q: *const u32 = p.cast::<u32>();
    // SAFETY: p points to a live f32, u32 has the same size and alignment.
    println!("cast:    {:#x}", unsafe { q.read() }); // 0x3fc00000
}

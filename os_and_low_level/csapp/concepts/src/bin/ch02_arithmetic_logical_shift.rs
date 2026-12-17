fn main() {
    let u: u32 = 0xF000_0000;
    let s: i32 = -7;

    println!("{:#010X}", u >> 4); // 0x0F000000: logical shift
    println!("{}", s >> 1); // -4: arithmetic shift rounds down
    println!("{}", s / 2); // -3: division rounds toward zero

    // Logical shift on a signed value: reinterpret the bits as unsigned first
    println!("{:#010X}", s.cast_unsigned() >> 4); // 0x0FFFFFFF

    // Handle out-of-range shift amounts explicitly
    let n = 32;
    println!("{:?}", u.checked_shr(n)); // None
    println!("{}", u.wrapping_shr(n)); // same as u >> 0, since n is masked to 0
    println!("{}", u.unbounded_shr(n)); // 0: all bits are shifted out
    println!("{}", s.unbounded_shr(n)); // -1: only sign bits remain
}

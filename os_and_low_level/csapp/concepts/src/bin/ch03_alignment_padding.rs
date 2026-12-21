use std::mem::{align_of, offset_of, size_of};

#[repr(C)] // layout exactly as a C compiler would do it
struct CLayout {
    a: u8,  // offset 0, then 3 bytes of padding
    b: u32, // offset 4, needs 4-byte alignment
    c: u8,  // offset 8, then 3 bytes of tail padding so the size is a multiple of the alignment
}

// Default repr(Rust): the compiler is free to reorder fields to remove padding.
struct RustLayout {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
union IntOrBytes {
    i: u32,
    bytes: [u8; 4],
}

fn main() {
    println!(
        "CLayout   size = {}, align = {}",
        size_of::<CLayout>(),
        align_of::<CLayout>()
    ); // 12, 4
    println!(
        "  offsets a = {}, b = {}, c = {}",
        offset_of!(CLayout, a),
        offset_of!(CLayout, b),
        offset_of!(CLayout, c)
    );
    println!("RustLayout size = {}", size_of::<RustLayout>()); // 8, fields reordered

    // Union: reinterpret the same 4 bytes. The result shows the endianness.
    let u = IntOrBytes { i: 0x0403_0201 };
    let bytes = unsafe { u.bytes };
    println!("bytes = {bytes:02x?}"); // [01, 02, 03, 04] on little-endian
    assert_eq!(bytes, 0x0403_0201u32.to_le_bytes());
}

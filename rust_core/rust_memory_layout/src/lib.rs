//! Types shared by the lessons and tests.

use std::mem::offset_of;

/// Declaration order is kept, so padding appears between fields.
#[repr(C)]
pub struct Ordered {
    pub a: u8,
    pub b: u64,
    pub c: u16,
}

/// The default representation: the compiler may reorder fields.
pub struct Reordered {
    pub a: u8,
    pub b: u64,
    pub c: u16,
}

/// Padded to a typical cache line size.
#[repr(align(64))]
pub struct CacheLine(pub u64);

// Layout assumptions checked at compile time
const _: () = assert!(size_of::<Ordered>() == 24);
const _: () = assert!(offset_of!(Ordered, b) == 8);
const _: () = assert!(align_of::<CacheLine>() == 64);

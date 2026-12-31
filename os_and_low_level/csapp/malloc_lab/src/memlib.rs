//! Bindings to the C heap simulator (memlib.c) shipped with the lab.

use core::ffi::{c_int, c_void};
use core::ptr::NonNull;

unsafe extern "C" {
    fn mem_sbrk(incr: c_int) -> *mut c_void;
    fn mem_heap_lo() -> *mut c_void;
    fn mem_heap_hi() -> *mut c_void;
}

/// Grows the heap by `incr` bytes and returns the start of the new area.
pub fn sbrk(incr: usize) -> Option<NonNull<u8>> {
    let incr = c_int::try_from(incr).ok()?;
    // SAFETY: the driver calls mem_init before any mm_* function.
    let p = unsafe { mem_sbrk(incr) };
    if p.addr() == usize::MAX {
        return None;
    }
    NonNull::new(p.cast())
}

/// First and last byte of the heap. Useful for a heap checker.
pub fn heap_bounds() -> (*mut u8, *mut u8) {
    // SAFETY: both functions only read memlib globals.
    unsafe { (mem_heap_lo().cast(), mem_heap_hi().cast()) }
}

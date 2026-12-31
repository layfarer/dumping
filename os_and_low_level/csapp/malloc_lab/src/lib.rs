//! C ABI required by mm.h. Put no allocator logic here.

mod heap;
mod memlib;

use core::ffi::{CStr, c_char, c_int, c_void};
use core::ptr::{self, NonNull};

/// Mirrors `team_t` in mm.h.
#[repr(C)]
pub struct Team {
    teamname: *const c_char,
    name1: *const c_char,
    id1: *const c_char,
    name2: *const c_char,
    id2: *const c_char,
}

// SAFETY: every pointer refers to an immutable 'static string.
unsafe impl Sync for Team {}

const fn s(x: &'static CStr) -> *const c_char {
    x.as_ptr()
}

#[unsafe(no_mangle)]
pub static team: Team = Team {
    teamname: s(c"ateam"),
    name1: s(c"Your Name"),
    id1: s(c"you@example.com"),
    name2: s(c""),
    id2: s(c""),
};

fn to_c(p: Option<NonNull<u8>>) -> *mut c_void {
    p.map_or(ptr::null_mut(), |p| p.as_ptr().cast())
}

#[unsafe(no_mangle)]
pub extern "C" fn mm_init() -> c_int {
    if heap::init().is_some() { 0 } else { -1 }
}

#[unsafe(no_mangle)]
pub extern "C" fn mm_malloc(size: usize) -> *mut c_void {
    to_c(heap::malloc(size))
}

/// # Safety
/// `p` is null or a live pointer returned by this allocator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mm_free(p: *mut c_void) {
    if let Some(bp) = NonNull::new(p.cast()) {
        // SAFETY: forwarded from the caller.
        unsafe { heap::free(bp) }
    }
}

/// # Safety
/// `p` is null or a live pointer returned by this allocator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mm_realloc(p: *mut c_void, size: usize) -> *mut c_void {
    let Some(bp) = NonNull::new(p.cast()) else {
        return mm_malloc(size);
    };
    if size == 0 {
        // SAFETY: forwarded from the caller.
        unsafe { heap::free(bp) };
        return ptr::null_mut();
    }
    // SAFETY: forwarded from the caller.
    to_c(unsafe { heap::realloc(bp, size) })
}

/// Heap checker for debugging. Returns 0 when every invariant holds.
#[unsafe(no_mangle)]
pub extern "C" fn mm_check() -> c_int {
    match heap::check() {
        Ok(()) => 0,
        Err(msg) => {
            eprintln!("mm_check: {msg}");
            -1
        }
    }
}

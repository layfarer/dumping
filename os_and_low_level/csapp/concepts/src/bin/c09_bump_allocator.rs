use std::alloc::{GlobalAlloc, Layout};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

const HEAP_SIZE: usize = 1 << 20;

/// Round `addr` up to a multiple of `align` (align must be a power of two).
fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

fn align_up_std(addr: usize, align: usize) -> usize {
    addr.next_multiple_of(align)
}

#[repr(align(16))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);
unsafe impl Sync for Heap {}

struct Bump {
    heap: Heap,
    next: AtomicUsize, // offset of the first free byte
}

impl Bump {
    const fn new() -> Self {
        Self {
            heap: Heap(UnsafeCell::new([0; HEAP_SIZE])),
            next: AtomicUsize::new(0),
        }
    }
}

unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base = self.heap.0.get() as usize;
        let reserved = self
            .next
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |cur| {
                let start = align_up_std(base + cur, layout.align()) - base;
                let end = start.checked_add(layout.size())?;
                (end <= HEAP_SIZE).then_some(end)
            });
        match reserved {
            Ok(old) => align_up_std(base + old, layout.align()) as *mut u8,
            Err(_) => std::ptr::null_mut(), // out of memory
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // A bump allocator never frees. This is the extreme case of memory leak.
    }
}

#[global_allocator]
static ALLOC: Bump = Bump::new();

fn main() {
    let v: Vec<u64> = (0..8).collect();
    println!(
        "{:p} aligned to 8: {}",
        v.as_ptr(),
        v.as_ptr() as usize % 8 == 0
    );
    assert_eq!(align_up(13, 16), align_up_std(13, 16));
}

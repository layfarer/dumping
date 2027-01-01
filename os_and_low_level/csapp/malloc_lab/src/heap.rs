//! Segregated explicit free lists, LIFO insertion, bounded best fit.
//! Allocated blocks have no footer (the next header stores PREV_ALLOC).
//!
//! Heap layout:
//! [list heads: CLASSES x u32][pad][prologue hdr, ftr][blocks...][epilogue]
//!
//! A block is identified by the offset of its payload from the heap base.
//! Free list links are u32 offsets (0 = none), so the minimum block is
//! 16 bytes on both 32-bit and 64-bit targets.
//!
//! Module invariant: every offset passed around here comes from valid heap
//! metadata, so it stays inside the memlib heap.

use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicPtr, Ordering};

use crate::memlib;

const WSIZE: usize = 4;
const DSIZE: usize = 8;
const MIN_BLOCK: usize = 16;
const CHUNKSIZE: usize = 1 << 12;
const CLASSES: usize = 12; // must be even to keep payloads 8-byte aligned
const PROLOGUE: usize = CLASSES * WSIZE + DSIZE; // prologue payload offset
const INIT_BYTES: usize = PROLOGUE + DSIZE;
const FIT_TRIES: usize = 8; // extra candidates examined after the first fit
const LARGE: usize = 96; // large requests are carved from the block's tail

const ALLOC: u32 = 1;
const PREV_ALLOC: u32 = 2;

static BASE: AtomicPtr<u8> = AtomicPtr::new(ptr::null_mut());

/// Converts a payload size into an aligned block size.
fn adjust_size(size: usize) -> Option<usize> {
    let asize = size.checked_add(WSIZE + DSIZE - 1)? & !(DSIZE - 1);
    (asize <= i32::MAX as usize).then_some(asize.max(MIN_BLOCK))
}

/// 16..=31 -> 0, 32..=63 -> 1, ... the last class holds everything larger.
fn class_of(size: usize) -> usize {
    (size.ilog2() as usize - 4).min(CLASSES - 1)
}

#[derive(Clone, Copy)]
struct Heap {
    base: NonNull<u8>,
}

impl Heap {
    fn get() -> Option<Self> {
        NonNull::new(BASE.load(Ordering::Relaxed)).map(|base| Self { base })
    }

    fn ptr(self, off: usize) -> NonNull<u8> {
        // SAFETY: module invariant, `off` is inside the heap.
        unsafe { self.base.add(off) }
    }

    fn offset(self, p: NonNull<u8>) -> usize {
        p.addr().get() - self.base.addr().get()
    }

    fn read(self, off: usize) -> u32 {
        // SAFETY: in bounds by the module invariant, 4-byte aligned.
        unsafe { self.ptr(off).cast::<u32>().read() }
    }

    fn write(self, off: usize, word: u32) {
        // SAFETY: same as `read`.
        unsafe { self.ptr(off).cast::<u32>().write(word) }
    }

    fn header(self, bp: usize) -> u32 {
        self.read(bp - WSIZE)
    }

    fn size(self, bp: usize) -> usize {
        (self.header(bp) & !7) as usize
    }

    fn is_alloc(self, bp: usize) -> bool {
        self.header(bp) & ALLOC != 0
    }

    fn prev_flag(self, bp: usize) -> u32 {
        self.header(bp) & PREV_ALLOC
    }

    /// Writes header and footer, then tells the next block we are free.
    fn set_free(self, bp: usize, size: usize, prev_flag: u32) {
        let word = size as u32 | prev_flag;
        self.write(bp - WSIZE, word);
        self.write(bp + size - DSIZE, word);
        let next_header = bp + size - WSIZE;
        self.write(next_header, self.read(next_header) & !PREV_ALLOC);
    }

    /// Writes the header only, then tells the next block we are in use.
    fn set_used(self, bp: usize, size: usize, prev_flag: u32) {
        self.write(bp - WSIZE, size as u32 | ALLOC | prev_flag);
        let next_header = bp + size - WSIZE;
        self.write(next_header, self.read(next_header) | PREV_ALLOC);
    }

    // Free list node: [pred: u32][succ: u32] at the start of the payload.

    fn pred(self, bp: usize) -> usize {
        self.read(bp) as usize
    }

    fn succ(self, bp: usize) -> usize {
        self.read(bp + WSIZE) as usize
    }

    fn head(self, class: usize) -> usize {
        self.read(class * WSIZE) as usize
    }

    fn insert(self, bp: usize) {
        let class = class_of(self.size(bp));
        let old = self.head(class);
        self.write(bp, 0);
        self.write(bp + WSIZE, old as u32);
        if old != 0 {
            self.write(old, bp as u32);
        }
        self.write(class * WSIZE, bp as u32);
    }

    /// Must be called before the block's size changes.
    fn remove(self, bp: usize) {
        let (pred, succ) = (self.pred(bp), self.succ(bp));
        if pred == 0 {
            self.write(class_of(self.size(bp)) * WSIZE, succ as u32);
        } else {
            self.write(pred + WSIZE, succ as u32);
        }
        if succ != 0 {
            self.write(succ, pred as u32);
        }
    }

    /// `bp` is marked free but not yet listed. Merges and lists it.
    fn coalesce(self, mut bp: usize) -> usize {
        let mut size = self.size(bp);
        let next = bp + size;
        if !self.is_alloc(next) {
            self.remove(next);
            size += self.size(next);
        }
        if self.prev_flag(bp) == 0 {
            let prev = bp - (self.read(bp - DSIZE) & !7) as usize;
            self.remove(prev);
            size += self.size(prev);
            bp = prev;
        }
        self.set_free(bp, size, self.prev_flag(bp));
        self.insert(bp);
        bp
    }

    fn extend(self, bytes: usize) -> Option<usize> {
        // The new payload starts where sbrk returns, so the old epilogue
        // word becomes its header.
        let bp = self.offset(memlib::sbrk(bytes)?);
        let prev_flag = self.prev_flag(bp);
        self.write(bp + bytes - WSIZE, ALLOC); // new epilogue
        self.set_free(bp, bytes, prev_flag);
        Some(self.coalesce(bp))
    }

    fn find_fit(self, asize: usize) -> Option<usize> {
        for class in class_of(asize)..CLASSES {
            let mut best: Option<(usize, usize)> = None; // (size, block)
            let mut tries = 0;
            let mut bp = self.head(class);
            while bp != 0 && tries < FIT_TRIES {
                let size = self.size(bp);
                if size >= asize && best.is_none_or(|(b, _)| size < b) {
                    best = Some((size, bp));
                }
                tries += usize::from(best.is_some());
                bp = self.succ(bp);
            }
            if let Some((_, bp)) = best {
                return Some(bp);
            }
        }
        None
    }

    /// Allocates `asize` bytes inside the free block `bp`.
    fn place(self, bp: usize, asize: usize) -> usize {
        let total = self.size(bp);
        let prev_flag = self.prev_flag(bp);
        let rest = total - asize;
        self.remove(bp);
        if rest < MIN_BLOCK {
            self.set_used(bp, total, prev_flag);
            bp
        } else if asize < LARGE {
            self.set_used(bp, asize, prev_flag);
            self.set_free(bp + asize, rest, PREV_ALLOC);
            self.insert(bp + asize);
            bp
        } else {
            self.set_free(bp, rest, prev_flag);
            self.insert(bp);
            self.set_used(bp + rest, asize, 0);
            bp + rest
        }
    }

    /// Splits the unused tail off an allocated block.
    fn shrink(self, bp: usize, asize: usize) {
        let total = self.size(bp);
        if total - asize >= MIN_BLOCK {
            self.set_used(bp, asize, self.prev_flag(bp));
            self.set_free(bp + asize, total - asize, PREV_ALLOC);
            self.coalesce(bp + asize);
        }
    }

    /// Tries to resize without a fresh malloc. Returns the new offset.
    fn resize(self, bp: usize, asize: usize) -> Option<usize> {
        let old = self.size(bp);
        if asize <= old {
            self.shrink(bp, asize);
            return Some(bp);
        }

        let next = bp + old;
        let next_free = if self.is_alloc(next) {
            0
        } else {
            self.size(next)
        };
        let forward = old + next_free;

        // 1. Absorb the next free block.
        if forward >= asize {
            self.remove(next);
            self.set_used(bp, forward, self.prev_flag(bp));
            self.shrink(bp, asize);
            return Some(bp);
        }

        // 2. At the end of the heap: request only the missing bytes.
        if self.size(bp + forward) == 0 {
            memlib::sbrk(asize - forward)?;
            if next_free != 0 {
                self.remove(next);
            }
            self.write(bp + asize - WSIZE, ALLOC); // new epilogue
            self.set_used(bp, asize, self.prev_flag(bp));
            return Some(bp);
        }

        // 3. Merge backwards and slide the payload down.
        if self.prev_flag(bp) == 0 {
            let prev = bp - (self.read(bp - DSIZE) & !7) as usize;
            let total = self.size(prev) + forward;
            if total >= asize {
                self.remove(prev);
                if next_free != 0 {
                    self.remove(next);
                }
                let prev_flag = self.prev_flag(prev);
                // SAFETY: both ranges are inside the heap and may overlap.
                unsafe {
                    ptr::copy(self.ptr(bp).as_ptr(), self.ptr(prev).as_ptr(), old - WSIZE);
                }
                self.set_used(prev, total, prev_flag);
                self.shrink(prev, asize);
                return Some(prev);
            }
        }
        None
    }

    fn check(self) -> Result<(), &'static str> {
        let end = memlib::heap_bounds().1.addr() + 1 - self.base.addr().get();
        let mut bp = PROLOGUE;
        let mut prev_alloc = true;
        let mut free_blocks = 0usize;
        loop {
            let size = self.size(bp);
            if !bp.is_multiple_of(DSIZE) {
                return Err("misaligned payload");
            }
            if (self.prev_flag(bp) != 0) != prev_alloc && bp != PROLOGUE {
                return Err("wrong PREV_ALLOC bit");
            }
            if size == 0 {
                break;
            }
            if bp + size > end || (bp != PROLOGUE && size < MIN_BLOCK) {
                return Err("bad block size");
            }
            prev_alloc = self.is_alloc(bp);
            if !prev_alloc {
                free_blocks += 1;
                if self.read(bp + size - DSIZE) != self.header(bp) {
                    return Err("header and footer differ");
                }
                if !self.is_alloc(bp + size) {
                    return Err("adjacent free blocks");
                }
            }
            bp += size;
        }
        if bp != end {
            return Err("epilogue is not at the end of the heap");
        }

        let mut listed = 0usize;
        for class in 0..CLASSES {
            let (mut prev, mut bp) = (0, self.head(class));
            while bp != 0 {
                listed += 1;
                if listed > free_blocks || bp >= end {
                    return Err("free list has a cycle or a stray node");
                }
                if self.is_alloc(bp) || class_of(self.size(bp)) != class {
                    return Err("wrong block in free list");
                }
                if self.pred(bp) != prev {
                    return Err("broken back link");
                }
                (prev, bp) = (bp, self.succ(bp));
            }
        }
        if listed != free_blocks {
            return Err("free block missing from the lists");
        }
        Ok(())
    }
}

pub fn init() -> Option<()> {
    let heap = Heap {
        base: memlib::sbrk(INIT_BYTES)?,
    };
    for class in 0..CLASSES {
        heap.write(class * WSIZE, 0);
    }
    let prologue = DSIZE as u32 | ALLOC | PREV_ALLOC;
    heap.write(PROLOGUE - DSIZE, 0); // padding
    heap.write(PROLOGUE - WSIZE, prologue);
    heap.write(PROLOGUE, prologue); // prologue footer
    heap.write(PROLOGUE + WSIZE, ALLOC | PREV_ALLOC); // epilogue
    BASE.store(heap.base.as_ptr(), Ordering::Relaxed);
    heap.extend(CHUNKSIZE)?;
    Some(())
}

pub fn malloc(size: usize) -> Option<NonNull<u8>> {
    if size == 0 {
        return None;
    }
    let heap = Heap::get()?;
    let asize = adjust_size(size)?;
    let bp = match heap.find_fit(asize) {
        Some(bp) => bp,
        None => heap.extend(asize.max(CHUNKSIZE))?,
    };
    Some(heap.ptr(heap.place(bp, asize)))
}

/// # Safety
/// `p` must come from `malloc` or `realloc` and must not be freed yet.
pub unsafe fn free(p: NonNull<u8>) {
    let Some(heap) = Heap::get() else { return };
    let bp = heap.offset(p);
    heap.set_free(bp, heap.size(bp), heap.prev_flag(bp));
    heap.coalesce(bp);
}

/// # Safety
/// Same contract as `free`. `size` is non-zero.
pub unsafe fn realloc(p: NonNull<u8>, size: usize) -> Option<NonNull<u8>> {
    let heap = Heap::get()?;
    let bp = heap.offset(p);
    let asize = adjust_size(size)?;
    if let Some(new) = heap.resize(bp, asize) {
        return Some(heap.ptr(new));
    }
    let old_payload = heap.size(bp) - WSIZE;
    let new = malloc(size)?;
    // SAFETY: `new` is a fresh block, so the ranges do not overlap.
    unsafe { ptr::copy_nonoverlapping(p.as_ptr(), new.as_ptr(), old_payload.min(size)) };
    // SAFETY: `p` is still live here.
    unsafe { free(p) };
    Some(new)
}

/// Verifies every heap invariant.
pub fn check() -> Result<(), &'static str> {
    Heap::get().ok_or("mm_init was not called")?.check()
}

use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::mem::MaybeUninit;

fn heap_value_lifecycle() {
    let layout = Layout::new::<String>(); // size + alignment

    // SAFETY: layout has a non-zero size
    let ptr = unsafe { alloc(layout) }.cast::<String>();
    if ptr.is_null() {
        handle_alloc_error(layout);
    }

    // SAFETY: ptr is valid, aligned and exclusively owned here
    unsafe {
        ptr.write(String::from("hello")); // init, does not drop the old garbage
        println!("{}", *ptr); // use
        ptr.drop_in_place(); // frees the String's own buffer
        dealloc(ptr.cast(), layout); // frees the outer slot
    }
}

fn uninit_std() {
    // Heap: allocate first, initialize later
    let mut slot = Box::<[u64]>::new_uninit_slice(4);
    for (i, cell) in slot.iter_mut().enumerate() {
        cell.write(i as u64 * 10);
    }
    // SAFETY: all 4 elements were written above
    let values = unsafe { slot.assume_init() };
    println!("{values:?}");

    // Stack: an array that is only partially initialized
    let mut buf = [const { MaybeUninit::<String>::uninit() }; 8];
    buf[0].write("a".to_owned());
    // SAFETY: buf[0] is initialized
    println!("{}", unsafe { buf[0].assume_init_ref() });
    // MaybeUninit never drops its content, so do it manually
    // SAFETY: buf[0] is initialized and not used afterwards
    unsafe { buf[0].assume_init_drop() };
}

fn main() {}

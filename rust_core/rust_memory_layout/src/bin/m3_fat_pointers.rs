//! Thin pointers, fat pointers and the `Vec` header.

use std::fmt::Display;

fn main() {
    println!("&u8          {}", size_of::<&u8>());
    println!("&[u8]        {}", size_of::<&[u8]>());
    println!("&str         {}", size_of::<&str>());
    println!("&dyn Display {}", size_of::<&dyn Display>());
    println!("Box<[u8]>    {}", size_of::<Box<[u8]>>());
    println!("String       {}", size_of::<String>());
    println!("Vec<u8>      {}", size_of::<Vec<u8>>());

    let mut v: Vec<u32> = Vec::with_capacity(4);
    v.extend([1, 2, 3, 4]);
    println!(
        "before: ptr={:p} len={} cap={}",
        v.as_ptr(),
        v.len(),
        v.capacity()
    );
    v.push(5); // may move the heap buffer
    println!(
        "after : ptr={:p} len={} cap={}",
        v.as_ptr(),
        v.len(),
        v.capacity()
    );

    let slice: &[u32] = &v[1..4];
    println!("slice : ptr={:p} len={}", slice.as_ptr(), slice.len());
}

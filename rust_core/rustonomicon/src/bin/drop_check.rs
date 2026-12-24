use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyBox<T> {
    ptr: NonNull<T>,
    _owns: PhantomData<T>, // tells the compiler we own a T
}

impl<T> MyBox<T> {
    fn new(value: T) -> Self {
        Self {
            ptr: NonNull::from(Box::leak(Box::new(value))),
            _owns: PhantomData,
        }
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: ptr comes from Box::leak and is freed exactly once
        unsafe { drop(Box::from_raw(self.ptr.as_ptr())) }
    }
}

fn demo() {
    let _b;
    let x = 1;
    _b = MyBox::new(&x); // error: `x` does not live long enough
}

fn demo_std() {
    let _b;
    let x = 1;
    _b = Box::new(&x); // OK: std Box uses #[may_dangle]
}

fn main() {}

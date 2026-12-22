use std::ffi::{c_char, c_int, c_void};

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

const RTLD_LAZY: c_int = 1; // Lazy binding, same idea as PLT/GOT

fn main() {
    unsafe {
        // load libm at run time instead of linking it at build time (Linux glibc name).
        let handle = dlopen(c"libm.so.6".as_ptr(), RTLD_LAZY);
        assert!(!handle.is_null(), "dlopen failed");

        let sym = dlsym(handle, c"cos".as_ptr());
        assert!(!sym.is_null(), "dlsym failed");

        let cos = std::mem::transmute::<*mut c_void, extern "C" fn(f64) -> f64>(sym);
        println!("cos(0.0) = {}", cos(0.0));

        dlclose(handle);
    }
}

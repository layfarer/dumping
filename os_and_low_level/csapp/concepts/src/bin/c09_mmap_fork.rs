use libc::*;
use std::ptr::null_mut;

fn demo(flags: c_int) -> i32 {
    unsafe {
        let p = mmap(
            null_mut(),
            4096,
            PROT_READ | PROT_WRITE,
            flags | MAP_ANONYMOUS, // anonymous = demand-zero page
            -1,
            0,
        );
        assert_ne!(p, MAP_FAILED);
        let p = p as *mut i32;
        *p = 1;

        let pid = fork();
        assert!(pid >= 0);
        if pid == 0 {
            *p = 2; // private: triggers copy-on-write, shared: writes the same physical page
            _exit(0);
        }
        waitpid(pid, null_mut(), 0);
        let seen = *p;
        munmap(p as *mut c_void, 4096);
        seen
    }
}

fn main() {
    println!("MAP_SHARED  -> parent sees {}", demo(MAP_SHARED)); // 2
    println!("MAP_PRIVATE -> parent sees {}", demo(MAP_PRIVATE)); // 1
}

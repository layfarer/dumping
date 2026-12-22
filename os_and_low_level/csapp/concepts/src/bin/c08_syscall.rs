use core::arch::asm;
use std::io::Write;

const SYS_WRITE: u64 = 1;
const STDOUT: u64 = 1;

/// write(fd, buf, len) without libc. Return bytes written, or a negative errno.
fn raw_write(fd: u64, buf: &[u8]) -> i64 {
    let ret: i64;
    unsafe {
        asm!(
                "syscall",
                inlateout("rax") SYS_WRITE as i64 => ret, // syscall number in, return value out
                in("rdi") fd,
                in("rsi") buf.as_ptr(),
                in("rdx") buf.len(),
                lateout("rcx") _,
                lateout("r11") _,
                options(nostack),
        );
    }
    ret
}

fn main() -> std::io::Result<()> {
    let n = raw_write(STDOUT, b"hello from raw syscall\n");
    println!("raw_write returns {n}");

    // std version: goes through libc write underneath
    std::io::stdout().write_all(b"hello from std\n")
}

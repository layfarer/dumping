use core::arch::asm;

/// A[i] for an array of u64, using the Imm(rb, ri, s) addressing mode with s = 8.
/// AT&T: movq(%rdi,%rsi,8), %rax
fn load_elem(arr: &[u64], i: usize) -> u64 {
    assert!(
        i < arr.len(),
        "the CPU does no bounds check, so we do it manually"
    );
    let r: u64;
    unsafe {
        asm!(
            "mov {r}, [{base} + {i}*8]",
            r = out(reg) r,
            base = in(reg) arr.as_ptr(),
            i = in(reg) i,
            options(readonly, nostack, preserves_flags),
        );
    }
    r
}

fn load_elem_std(arr: &[u64], i: usize) -> u64 {
    arr[i] // Compiler emits mov + bound check
}

fn main() {
    let a = [10u64, 20, 30, 40];
    for i in 0..a.len() {
        assert_eq!(load_elem(&a, i), load_elem_std(&a, i));
    }
    println!("A[2] = {}", load_elem(&a, 2));
}

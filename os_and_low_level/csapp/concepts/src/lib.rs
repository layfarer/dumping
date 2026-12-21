// Compile with: cargo rustc --release --lib -- --emit asm -C llvm-args=-x86-asm-syntax=att
// Output: target/release/deps/*.s
//
// Note: rust asm!() emits Intel syntax asm.

/// x*3 + y. Expect `leaq (%rdi,%rdi,2), %rax` then `addq %rsi, %rax` then `retq`.
#[unsafe(no_mangle)]
pub extern "C" fn mul3_add(x: i64, y: i64) -> i64 {
    x.wrapping_mul(3).wrapping_add(y)
}

/// Conditional: with optimization this typically becomes cmp + cmov, with no branch.
#[unsafe(no_mangle)]
pub extern "C" fn max_i64(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
}

/// Dense match: LLVM usually emits a jump table (jmp *table(,%rax,8)).
#[unsafe(no_mangle)]
pub extern "C" fn switch_demo(x: u32) -> u32 {
    match x {
        0 => 10,
        1 => 25,
        2 => 7,
        3 => 92,
        4 => 41,
        5 => 3,
        _ => 0,
    }
}

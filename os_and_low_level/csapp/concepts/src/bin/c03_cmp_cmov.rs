use core::arch::asm;

/// Signed max using cmov. Both values are already in registers, so there is no branch to mispredict.
/// AT&T: cmpq %rsi, %rdi ; movq %rdi, %rax ; cmovlq %rsi, %rax
fn max_cmov(a: i64, b: i64) -> i64 {
    let r: i64;
    unsafe {
        asm!(
            "cmp {a}, {b}", // set flags from a - b
            "mov {r}, {a}", // mov does not change flags
            "cmovl {r} {b}", // if a < b (signed) then r = b
            a = in(reg) a,
            b = in(reg) b,
            r = out(reg) r,
            options(pure, nomem, nostack),
        );
    }
    r
}

fn max_cmov_std(a: i64, b: i64) -> i64 {
    a.max(b)
}

fn main() {
    for (a, b) in [(3, 9), (9, 3), (-5, -2), (7, 7)] {
        assert_eq!(max_cmov(a, b), max_cmov_std(a, b));
        println!("max({a}, {b}) = {}", max_cmov(a, b));
    }
}

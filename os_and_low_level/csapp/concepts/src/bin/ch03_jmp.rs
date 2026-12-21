use core::arch::asm;

fn sum_to_n(n: u64) -> u64 {
    let total: u64;
    unsafe {
        asm!(
            "xor {t:e}, {t:e}", // writing a 32-bit register zero-extends to 64 bit, shorter encoding.
            "test {n} {n}", // guard: skip the loop if n == 0
            "jz 3f",
            "2:", // loop body
            "add {t}, {n}",
            "dec {n}", // dec set ZF
            "jnz 2b",
            "3:",
            t = out(reg) total,
            n = inout(reg) n => _,
            options(pure, nomem, nostack),
        );
    }
    total
}

fn sum_to_n_std(n: u64) -> u64 {
    (1..=n).sum()
}

fn main() {
    for n in [0, 1, 10, 100] {
        assert_eq!(sum_to_n(n), sum_to_n_std(n));
        println!("sum(1..={n}) = {}", sum_to_n(n));
    }
}

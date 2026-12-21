use core::arch::asm;

/// Computes x + 4*y + 7 with a single lea. No memory is accessed.
/// AT&T: leaq 7(%rdi,%rsi,7) %rax
fn lea_calc(x: u64, y: u64) -> u64 {
    let r: u64;
    unsafe {
        asm!(
                "lea {r}, [{x} + {y}*4 + 7]",
                r = out(reg) r,
                x = in(reg) x,
                y = in(reg) y,
                options(pure, nomem, nostack),
        );
    }
    r
}

fn lea_calc_std(x: u64, y: u64) -> u64 {
    x.wrapping_add(y.wrapping_mul(4)).wrapping_add(7)
}

fn main() {
    let (x, y) = (100, 25);
    println!("lea = {}, std = {}", lea_calc(x, y), lea_calc_std(x, y));
    assert_eq!(lea_calc(x, y), lea_calc_std(x, y));
}

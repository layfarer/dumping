use core::arch::asm;

fn read_rsp() -> usize {
    let r: usize;
    unsafe { asm!("mov {}, rsp", out(reg) r, options(nomem, preserves_flags)) };
    r
}

/// Address of local variable: it lives in this function's stack frame.
fn local_addr_std() -> usize {
    let x = 0u8;
    &raw const x as usize
}

#[inline(never)]
fn recurse(depth: u32) {
    println!(
        "depth: {depth}: rsp = {:#x}, local = {:#x}",
        read_rsp(),
        local_addr_std()
    );
    if depth < 3 {
        recurse(depth + 1);
    }
}

fn main() {
    recurse(0);
}

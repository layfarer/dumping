//! 48-bit VA = 4 * 9-bit page table index + 12-bit VPO.

/// Return ([level1, level2, level3, level4] indices, VPO).
fn split_va(va: u64) -> ([usize; 4], u64) {
    let idx = [
        ((va >> 39) & 0x1ff) as usize,
        ((va >> 30) & 0x1ff) as usize,
        ((va >> 21) & 0x1ff) as usize,
        ((va >> 12) & 0x1ff) as usize,
    ];
    (idx, va & 0x1ff)
}

fn split_va_std(va: u64) -> ([usize; 4], u64) {
    const LEVEL_BITS: u32 = 9;
    const PAGE_BITS: u32 = 12;
    let idx = std::array::from_fn(|i| {
        let shift = PAGE_BITS + LEVEL_BITS * (3 - i as u32);
        ((va >> shift) % (1 << LEVEL_BITS)) as usize
    });
    (idx, va % (1 << PAGE_BITS))
}

fn main() {
    let va = 0x0000_7f12_3456_789a;
    println!("{:?}", split_va(va));
    assert_eq!(split_va(va), split_va_std(va));
}

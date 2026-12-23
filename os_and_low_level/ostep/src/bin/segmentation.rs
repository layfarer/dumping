#[derive(Clone, Copy)]
struct Segment {
    base: u32,
    size: u32,
    grows_negative: bool, // the stack grows toward lower addresses
}

const MAX_SEG: u32 = 4096; // 2^12 bytes addressable per segment

fn translate(va: u32, segs: &[Segment; 4]) -> Result<u32, &'static str> {
    let seg = &segs[((va >> 12) & 0b11) as usize];
    let offset = va & (MAX_SEG - 1);
    if seg.grows_negative {
        // Stack: offset counts from the top of the segment, so subtract the max segment size.
        let neg = offset as i32 - MAX_SEG as i32;
        if neg.unsigned_abs() > seg.size {
            return Err("segmentation fault");
        }
        Ok((seg.base as i32 + neg) as u32)
    } else {
        if offset >= seg.size {
            return Err("segmentation fault");
        }
        Ok(seg.base + offset)
    }
}

fn main() {
    let kb = 1024;
    let unused = Segment {
        base: 0,
        size: 0,
        grows_negative: false,
    };
    let segs = [
        Segment {
            base: 32 * kb,
            size: 2 * kb,
            grows_negative: false,
        }, // 00 code
        Segment {
            base: 34 * kb,
            size: 3 * kb,
            grows_negative: false,
        }, // 01 heap
        unused, // 10 unused
        Segment {
            base: 28 * kb,
            size: 2 * kb,
            grows_negative: true,
        }, // 11 stack
    ];

    assert_eq!(translate(100, &segs), Ok(32 * kb + 100)); // code
    assert_eq!(translate(4200, &segs), Ok(34 * kb + 104)); // heap, offset 104
    assert_eq!(translate(15 * kb, &segs), Ok(27 * kb)); // stack, offset -1KB
    assert!(translate(7 * kb, &segs).is_err()); // past the end of the heap
    println!("all translations match the OSTEP examples");
}

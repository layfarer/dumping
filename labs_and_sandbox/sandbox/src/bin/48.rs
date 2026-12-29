use std::hint::black_box;

fn main() {
    let data = [1u8, 2, 3, 4];
    let v = &data[..2];
    let i = black_box(3);

    // UB: index 3 is outside the slice, even though it is inside `data`
    let x = unsafe { *v.get_unchecked(i) };
    println!("{x}");
}

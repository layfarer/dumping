use performance::{sum_cols, sum_lanes_f32, sum_rows, sum_serial_f32};

#[test]
fn traversal_order_does_not_change_the_result() {
    let data: Vec<u64> = (0..100).collect();
    assert_eq!(sum_rows(&data, 10), 4950);
    assert_eq!(sum_cols(&data, 10), 4950);
}

#[test]
fn lanes_match_serial_including_the_remainder() {
    // Small integers are exact in f32, so reordering cannot change the sum
    let data: Vec<f32> = (0..1003).map(|i| (i % 4) as f32).collect();
    assert_eq!(sum_lanes_f32(&data), sum_serial_f32(&data));
}

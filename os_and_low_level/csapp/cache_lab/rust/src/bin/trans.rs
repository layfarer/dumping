const BLOCK: usize = 8;

/// A is rows x cols, B is cols * rows, both row-major. Write B = Aᵀ
pub fn transpose(a: &[i32], b: &mut [i32], rows: usize, cols: usize) {
    assert_eq!(a.len(), rows * cols);
    assert_eq!(b.len(), rows * cols);

    for bi in (0..rows).step_by(BLOCK) {
        for bj in (0..cols).step_by(BLOCK) {
            for i in bi..(bi + BLOCK).min(rows) {
                for j in bj..(bj + BLOCK).min(cols) {
                    b[j * rows + i] = a[i * cols + j];
                }
            }
        }
    }
}

fn main() {
    let (rows, cols) = (67, 61);
    let a: Vec<i32> = (0..(rows * cols) as i32).collect();
    let mut b = vec![0; rows * cols];
    transpose(&a, &mut b, rows, cols);
    println!("b[0..5] = {:?}", &b[..5]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_naive_transpose() {
        for (rows, cols) in [(32, 32), (64, 64), (67, 61), (1, 5), (9, 1)] {
            let a: Vec<i32> = (0..(rows * cols) as i32).collect();
            let mut b = vec![0; rows * cols];
            transpose(&a, &mut b, rows, cols);

            for i in 0..rows {
                for j in 0..cols {
                    assert_eq!(b[j * rows + i], a[i * cols + j]);
                }
            }
        }
    }
}

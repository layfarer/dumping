use std::hint::black_box;

/// ijk: inner loop walks b column-wise (stride n), bad spatial locality.
fn matmul_ijk(a: &[f64], b: &[f64], c: &mut [f64], n: usize) {
    for i in 0..n {
        for j in 0..n {
            let mut sum = 0.0;
            for k in 0..n {
                sum += a[i * n + k] * b[k * n + j];
            }
            c[i * n + j] = sum;
        }
    }
}

/// ikj: inner loop walks b and c row-wise (stride 1), much better locality.
/// `c` must be zero-initialized.
fn matmul_ikj(a: &[f64], b: &[f64], c: &mut [f64], n: usize) {
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            for j in 0..n {
                c[i * n + j] += aik * b[k * n + j];
            }
        }
    }
}

/// ikj using row chunks and zip, no manual index math and no bounds checks in the inner loop.
fn matmul_ikj_std(a: &[f64], b: &[f64], c: &mut [f64], n: usize) {
    assert!(a.len() == n * n && b.len() == n * n && c.len() == n * n);
    for (c_row, a_row) in c.chunks_exact_mut(n).zip(a.chunks_exact(n)) {
        for (&aik, b_row) in a_row.iter().zip(b.chunks_exact(n)) {
            for (cij, &bkj) in c_row.iter_mut().zip(b_row) {
                *cij += aik * bkj;
            }
        }
    }
}

fn main() {
    use std::time::Instant;
    let n = 2048;
    let a = vec![1.0; n * n];
    let b = vec![2.0; n * n];

    let mut c = vec![0.0; n * n];
    let t = Instant::now();
    matmul_ijk(&a, &b, &mut c, n);
    black_box(&c);
    println!("ijk     : {:?}", t.elapsed());

    let mut c = vec![0.0; n * n];
    let t = Instant::now();
    matmul_ikj(&a, &b, &mut c, n);
    black_box(&c);
    println!("ikj     : {:?}", t.elapsed());

    let mut c = vec![0.0; n * n];
    let t = Instant::now();
    matmul_ikj_std(&a, &b, &mut c, n);
    black_box(&c);
    println!("ikj_std : {:?}", t.elapsed());
}

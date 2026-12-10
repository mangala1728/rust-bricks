use rust_bricks::math_cholesky_2x2::math_cholesky_decompose_2x2;

#[test]
fn golden_values() {
    // Golden matrix A = [[4, 2], [2, 5]]
    let (l11, l21, l22) = math_cholesky_decompose_2x2(4.0, 2.0, 5.0)
        .expect("golden decomposition must succeed");

    assert!((l11 - 2.0).abs() < 1e-12);
    assert!((l21 - 1.0).abs() < 1e-12);
    assert!((l22 - 2.0).abs() < 1e-12);

    // Non‑positive‑definite cases
    assert!(math_cholesky_decompose_2x2(-1.0, 0.0, 1.0).is_none());
    assert!(math_cholesky_decompose_2x2(1.0, 2.0, 1.0).is_none());
}

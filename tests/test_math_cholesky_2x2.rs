use rust_bricks::math_cholesky_2x2::math_cholesky_decompose_2x2;

#[test]
fn golden_math_cholesky_2x2() {
    // Golden matrix A = [[4, 2], [2, 5]]
    let (l11, l21, l22) = math_cholesky_decompose_2x2(4.0, 2.0, 5.0)
        .expect("valid positive‑definite matrix should succeed");

    const EPS: f64 = 1e-12;
    assert!((l11 - 2.0).abs() < EPS, "l11 mismatch");
    assert!((l21 - 1.0).abs() < EPS, "l21 mismatch");
    assert!((l22 - 2.0).abs() < EPS, "l22 mismatch");

    // Non‑positive‑definite cases must yield None
    assert!(math_cholesky_decompose_2x2(-1.0, 0.0, 1.0).is_none());
    assert!(math_cholesky_decompose_2x2(1.0, 2.0, 1.0).is_none());
}

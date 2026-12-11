use rust_bricks::math_cholesky_2x2::*;

/// Verify the golden decomposition for a known SPD matrix.
#[test]
fn golden_decompose() {
    let (l11, l21, l22) = math_cholesky_decompose_2x2(4.0, 2.0, 5.0)
        .expect("valid SPD matrix should decompose");
    assert!((l11 - 2.0).abs() < 1e-12);
    assert!((l21 - 1.0).abs() < 1e-12);
    assert!((l22 - 2.0).abs() < 1e-12);
}

/// `a` non‑positive ⇒ not SPD.
#[test]
fn reject_non_positive_a() {
    assert!(math_cholesky_decompose_2x2(-1.0, 0.0, 1.0).is_none());
}

/// Negative determinant ⇒ not SPD.
#[test]
fn reject_non_positive_definite() {
    assert!(math_cholesky_decompose_2x2(1.0, 2.0, 1.0).is_none());
}

/// Any non‑finite input must be rejected.
#[test]
fn reject_non_finite_inputs() {
    assert!(math_cholesky_decompose_2x2(f64::NAN, 0.0, 1.0).is_none());
    assert!(math_cholesky_decompose_2x2(1.0, f64::INFINITY, 1.0).is_none());
    assert!(math_cholesky_decompose_2x2(1.0, 0.0, f64::NEG_INFINITY).is_none());
}

// ## Map
// Role: Integration test for OLS 1D linear regression (math_linear_regression_ols)
// Inputs: predefined golden vectors
// Outputs: assertions on slope, intercept, and R²
// Invariants: use only std, no unsafe, no recursion

use rust_bricks::math_linear_regression_ols::math_linear_regression_ols;

/// Helper to compare floating point numbers within a tolerance.
fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() < eps
}

#[test]
fn test_perfect_line() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [3.0, 5.0, 7.0, 9.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap(); // @safety-proof
    assert!(approx_eq(m, 2.0, 1e-12));
    assert!(approx_eq(b, 1.0, 1e-12));
    assert!(approx_eq(r2, 1.0, 1e-12));
}

#[test]
fn test_imperfect_fit() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [1.0, 2.0, 2.0, 3.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap(); // @safety-proof
    assert!(approx_eq(m, 0.6, 1e-12));
    assert!(approx_eq(b, 1.1, 1e-12));
    assert!(approx_eq(r2, 0.9, 1e-12));
}

#[test]
fn test_negative_slope() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [3.0, 2.0, 2.0, 1.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap(); // @safety-proof
    assert!(approx_eq(m, -0.6, 1e-12));
    assert!(approx_eq(b, 2.9, 1e-12));
    assert!(approx_eq(r2, 0.9, 1e-12));
}

#[test]
fn test_constant_y() {
    let x = [0.0, 1.0, 2.0];
    let y = [5.0, 5.0, 5.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap(); // @safety-proof
    assert!(m.abs() < 1e-12);
    assert!(approx_eq(b, 5.0, 1e-12));
    assert!(approx_eq(r2, 1.0, 1e-12));
}

#[test]
fn test_large_offset_x() {
    let x = [1000.0, 1001.0, 1002.0];
    let y = [0.0, 1.0, 2.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap(); // @safety-proof
    assert!(approx_eq(m, 1.0, 1e-9));
    assert!(approx_eq(b, -1000.0, 1e-9));
    assert!(approx_eq(r2, 1.0, 1e-12));
}

#[test]
fn test_invalid_inputs() {
    // x constant (degenerate)
    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none());

    // too few points
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none());

    // length mismatch
    let x = [1.0, 2.0, 3.0, 4.0];
    assert!(math_linear_regression_ols(&x, &[1.0, 2.0]).is_none());

    // NaN in data
    assert!(math_linear_regression_ols(&[0.0, f64::NAN], &[1.0, 2.0]).is_none());

    // Infinite in data
    assert!(math_linear_regression_ols(&[0.0, 1.0], &[1.0, f64::INFINITY]).is_none());

    // empty slices
    let empty: [f64; 0] = [];
    assert!(math_linear_regression_ols(&empty, &empty).is_none());
}

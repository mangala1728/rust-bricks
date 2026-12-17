// ## Map
// Role: Integration test for OLS 1‑D linear regression
// Inputs: various deterministic data sets
// Outputs: assertions on slope, intercept, R²
// Invariants: pure std, no super::* usage

use rust_bricks::math_linear_regression_ols::math_linear_regression_ols;

#[test]
fn golden_perfect_line() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [3.0, 5.0, 7.0, 9.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!((m - 2.0).abs() < 1e-12);
    assert!((b - 1.0).abs() < 1e-12);
    assert!((r2 - 1.0).abs() < 1e-12);
}

#[test]
fn golden_imperfect_fit() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [1.0, 2.0, 2.0, 3.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!((m - 0.6).abs() < 1e-12);
    assert!((b - 1.1).abs() < 1e-12);
    assert!((r2 - 0.9).abs() < 1e-12);
}

#[test]
fn golden_negative_slope() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [3.0, 2.0, 2.0, 1.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!((m + 0.6).abs() < 1e-12);
    assert!((b - 2.9).abs() < 1e-12);
    assert!((r2 - 0.9).abs() < 1e-12);
}

#[test]
fn golden_constant_y() {
    let x = [0.0, 1.0, 2.0];
    let y = [5.0, 5.0, 5.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!(m.abs() < 1e-12);
    assert!((b - 5.0).abs() < 1e-12);
    assert!((r2 - 1.0).abs() < 1e-12);
}

#[test]
fn golden_large_offset_x() {
    let x = [1000.0, 1001.0, 1002.0];
    let y = [0.0, 1.0, 2.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!((m - 1.0).abs() < 1e-9);
    assert!((b + 1000.0).abs() < 1e-9);
    assert!((r2 - 1.0).abs() < 1e-12);
}

#[test]
fn golden_invalid_cases() {
    // degenerate x (all equal)
    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none());
    // too few points
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none());
    // length mismatch
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 2.0];
    assert!(math_linear_regression_ols(&x, &y).is_none());
    // NaN present
    assert!(math_linear_regression_ols(&[0.0, f64::NAN], &[1.0, 2.0]).is_none());
    // Infinite present
    assert!(math_linear_regression_ols(&[0.0, 1.0], &[1.0, f64::INFINITY]).is_none());
    // empty slices
    let empty: [f64; 0] = [];
    assert!(math_linear_regression_ols(&empty, &empty).is_none());
}

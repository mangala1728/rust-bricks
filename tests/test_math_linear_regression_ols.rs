// ## Map
// Role: Integration test for OLS 1‑D linear regression (slope, intercept, R²)
// Inputs: x: &[f64], y: &[f64]
// Outputs: asserts on deterministic golden values

use rust_bricks::math_linear_regression_ols::math_linear_regression_ols;

/// @outputs: 0
#[test]
fn golden_values_basic_line() {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [3.0_f64, 5.0, 7.0, 9.0];

    // @safety-proof: test guarantees the function returns Some for valid data
    let (m, b, r2) = math_linear_regression_ols(&x, &y).expect("valid OLS result");

    assert!((m - 2.0).abs() < 1e-12, "slope ≈ 2.0");
    assert!((b - 1.0).abs() < 1e-12, "intercept ≈ 1.0");
    assert!((r2 - 1.0).abs() < 1e-12, "R² ≈ 1.0");
}

/// @outputs: 0
#[test]
fn guard_degenerate_x() {
    // x values are constant → variance zero → should return None
    assert!(math_linear_regression_ols(&[1.0_f64, 1.0], &[2.0, 3.0]).is_none());
}

/// @outputs: 0
#[test]
fn guard_insufficient_points() {
    // only one point → not enough data
    assert!(math_linear_regression_ols(&[1.0_f64], &[2.0]).is_none());
}

/// @outputs: 0
#[test]
fn guard_length_mismatch() {
    // mismatched lengths → None
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [1.0_f64, 2.0];
    assert!(math_linear_regression_ols(&x, &y).is_none());
}

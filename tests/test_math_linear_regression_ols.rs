use rust_bricks::math_linear_regression_ols::*;

#[test]
fn golden_linear_relationship() {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [3.0_f64, 5.0, 7.0, 9.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).expect("valid data");

    assert!((m - 2.0).abs() < 1e-12, "slope ≈ 2.0");
    assert!((b - 1.0).abs() < 1e-12, "intercept ≈ 1.0");
    assert!((r2 - 1.0).abs() < 1e-12, "R² ≈ 1.0");
}

#[test]
fn guard_degenerate_x() {
    // all x equal → variance zero
    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none());
}

#[test]
fn guard_insufficient_points() {
    // less than two points
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none());
}

#[test]
fn guard_length_mismatch() {
    // length mismatch
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 2.0];
    assert!(math_linear_regression_ols(&x, &y).is_none());
}

use rust_bricks::math_linear_regression_ols::*;

#[test]
fn test_ols_golden() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [3.0, 5.0, 7.0, 9.0];

    // @safety-proof: inputs satisfy all guards, function must return Some
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();

    assert!((m - 2.0).abs() < 1e-12);
    assert!((b - 1.0).abs() < 1e-12);
    assert!((r2 - 1.0).abs() < 1e-12);

    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none());
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none());
    assert!(math_linear_regression_ols(&x, &[1.0, 2.0]).is_none());
}

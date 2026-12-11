// 本檔由 cloud_farmer 依 specs/math_linear_regression_ols.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::math_linear_regression_ols::*;

#[test]
fn golden_vectors_from_spec() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [3.0, 5.0, 7.0, 9.0];
    let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
    assert!((m - 2.0).abs() < 1e-12, "spec golden vector #1");
    assert!((b - 1.0).abs() < 1e-12, "spec golden vector #2");
    assert!((r2 - 1.0).abs() < 1e-12, "spec golden vector #3");
    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none(), "spec golden vector #4");
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none(), "spec golden vector #5");
    assert!(math_linear_regression_ols(&x, &[1.0, 2.0]).is_none(), "spec golden vector #6");
}

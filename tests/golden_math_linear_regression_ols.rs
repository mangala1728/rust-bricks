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
    let (m2, b2, r22) = math_linear_regression_ols(&[0.0, 1.0, 2.0, 3.0], &[1.0, 2.0, 2.0, 3.0]).unwrap();
    assert!((m2 - 0.6).abs() < 1e-12, "spec golden vector #4");
    assert!((b2 - 1.1).abs() < 1e-12, "spec golden vector #5");
    assert!((r22 - 0.9).abs() < 1e-12, "spec golden vector #6");
    let (m3, b3, r23) = math_linear_regression_ols(&[0.0, 1.0, 2.0, 3.0], &[3.0, 2.0, 2.0, 1.0]).unwrap();
    assert!((m3 + 0.6).abs() < 1e-12, "spec golden vector #7");
    assert!((b3 - 2.9).abs() < 1e-12, "spec golden vector #8");
    assert!((r23 - 0.9).abs() < 1e-12, "spec golden vector #9");
    let (m4, b4, r24) = math_linear_regression_ols(&[0.0, 1.0, 2.0], &[5.0, 5.0, 5.0]).unwrap();
    assert!(m4.abs() < 1e-12, "spec golden vector #10");
    assert!((b4 - 5.0).abs() < 1e-12, "spec golden vector #11");
    assert!((r24 - 1.0).abs() < 1e-12, "spec golden vector #12");
    let (m5, b5, r25) = math_linear_regression_ols(&[1000.0, 1001.0, 1002.0], &[0.0, 1.0, 2.0]).unwrap();
    assert!((m5 - 1.0).abs() < 1e-9, "spec golden vector #13");
    assert!((b5 + 1000.0).abs() < 1e-9, "spec golden vector #14");
    assert!((r25 - 1.0).abs() < 1e-12, "spec golden vector #15");
    assert!(math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none(), "spec golden vector #16");
    assert!(math_linear_regression_ols(&[1.0], &[2.0]).is_none(), "spec golden vector #17");
    assert!(math_linear_regression_ols(&x, &[1.0, 2.0]).is_none(), "spec golden vector #18");
    assert!(math_linear_regression_ols(&[0.0, f64::NAN], &[1.0, 2.0]).is_none(), "spec golden vector #19");
    assert!(math_linear_regression_ols(&[0.0, 1.0], &[1.0, f64::INFINITY]).is_none(), "spec golden vector #20");
    assert!(math_linear_regression_ols(&[], &[]).is_none(), "spec golden vector #21");
}

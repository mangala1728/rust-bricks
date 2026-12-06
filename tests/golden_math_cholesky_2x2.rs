// 本檔由 cloud_farmer 依 specs/math_cholesky_2x2.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::math_cholesky_2x2::*;

#[test]
fn golden_vectors_from_spec() {
    let (l11, l21, l22) = math_cholesky_decompose_2x2(4.0, 2.0, 5.0).unwrap();
    assert!((l11 - 2.0).abs() < 1e-12, "spec golden vector #1");
    assert!((l21 - 1.0).abs() < 1e-12, "spec golden vector #2");
    assert!((l22 - 2.0).abs() < 1e-12, "spec golden vector #3");
    assert!(math_cholesky_decompose_2x2(-1.0, 0.0, 1.0).is_none(), "spec golden vector #4");
    assert!(math_cholesky_decompose_2x2(1.0, 2.0, 1.0).is_none(), "spec golden vector #5");
}

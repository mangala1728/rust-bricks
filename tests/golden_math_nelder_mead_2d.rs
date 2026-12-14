// 本檔由 cloud_farmer 依 specs/math_nelder_mead_2d.md 的 ```golden 區塊自動產生：預期值只能改規格書，不得手改本檔。
use rust_bricks::math_nelder_mead_2d::*;

#[test]
fn golden_vectors_from_spec() {
    let xr = math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0).unwrap();
    assert!((xr[0] - 1.0).abs() < 1e-12, "spec golden vector #1");
    assert!((xr[1] - (-2.0)).abs() < 1e-12, "spec golden vector #2");
    let xe = math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 2.0).unwrap();
    assert!((xe[0] - 1.0).abs() < 1e-12, "spec golden vector #3");
    assert!((xe[1] - (-4.0)).abs() < 1e-12, "spec golden vector #4");
    assert!(math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 0.0).is_none(), "spec golden vector #5");
    assert!(math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 1.0).is_none(), "spec golden vector #6");
}

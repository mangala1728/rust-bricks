use rust_bricks::math_nelder_mead_2d::*;

const EPS: f64 = 1e-12;

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

#[test]
fn test_reflection_goldens() {
    let xr = math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0)
        .expect("valid reflection should succeed");
    assert!(approx_eq(xr[0], 1.0));
    assert!(approx_eq(xr[1], -2.0));
}

#[test]
fn test_expansion_goldens() {
    let xe = math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 2.0)
        .expect("valid expansion should succeed");
    assert!(approx_eq(xe[0], 1.0));
    assert!(approx_eq(xe[1], -4.0));
}

#[test]
fn test_reflection_invalid_alpha() {
    assert!(math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 0.0).is_none());
}

#[test]
fn test_expansion_invalid_gamma() {
    assert!(math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 1.0).is_none());
}

#[test]
fn test_reflection_non_finite_input() {
    let nan = f64::NAN;
    assert!(math_simplex_2d_reflect([nan, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0).is_none());
    assert!(math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [nan, 2.0], 1.0).is_none());
}

#[test]
fn test_expansion_non_finite_input() {
    let inf = f64::INFINITY;
    assert!(math_simplex_2d_expand([inf, 0.0], [1.0, -2.0], 2.0).is_none());
    assert!(math_simplex_2d_expand([1.0, 0.0], [inf, -2.0], 2.0).is_none());
}

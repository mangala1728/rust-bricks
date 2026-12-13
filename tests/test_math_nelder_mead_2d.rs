// ## Map
// Role: integration test for 2D Nelder-Mead simplex operations
// Inputs: none (hard‑coded golden values)
// Outputs: test pass/fail
// Invariants: zero external crates, deterministic golden‑value assertions

use rust_bricks::math_nelder_mead_2d::*;

#[test]
fn test_reflection_and_expansion_golden() {
    // reflection golden case
    let xr = math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0)
        .expect("valid reflection should produce a point");
    assert!((xr[0] - 1.0).abs() < 1e-12);
    assert!((xr[1] + 2.0).abs() < 1e-12);

    // expansion golden case
    let xe = math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 2.0)
        .expect("valid expansion should produce a point");
    assert!((xe[0] - 1.0).abs() < 1e-12);
    assert!((xe[1] + 4.0).abs() < 1e-12);
}

#[test]
fn test_domain_guards() {
    // alpha <= 0 must yield None
    assert!(math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 0.0).is_none());

    // gamma <= 1 must yield None
    assert!(math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 1.0).is_none());

    // non‑finite coordinate must yield None
    let nan = f64::NAN;
    assert!(math_simplex_2d_reflect([nan, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0).is_none());
    assert!(math_simplex_2d_expand([1.0, 0.0], [nan, -2.0], 2.0).is_none());
}

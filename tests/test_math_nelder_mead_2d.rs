// ## Map
// Role: integration test for 2D Nelder‑Mead simplex operations
// Inputs: none (uses golden values)
// Outputs: test results (assertions)
// Invariants: zero external crates, deterministic golden‑value checks

use rust_bricks::math_nelder_mead_2d::*;

#[test]
fn test_reflection_and_expansion_golden() {
    // ---- reflection ---------------------------------------------------------
    let xr = math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 1.0)
        .expect("valid reflection should succeed");
    assert!((xr[0] - 1.0).abs() < 1e-12, "xr.x mismatch");
    assert!((xr[1] + 2.0).abs() < 1e-12, "xr.y mismatch");

    // ---- expansion ----------------------------------------------------------
    let xe = math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 2.0)
        .expect("valid expansion should succeed");
    assert!((xe[0] - 1.0).abs() < 1e-12, "xe.x mismatch");
    assert!((xe[1] + 4.0).abs() < 1e-12, "xe.y mismatch");

    // ---- domain guard failures -----------------------------------------------
    assert!(math_simplex_2d_reflect([0.0, 0.0], [2.0, 0.0], [1.0, 2.0], 0.0).is_none(),
            "alpha == 0 must reject");
    assert!(math_simplex_2d_expand([1.0, 0.0], [1.0, -2.0], 1.0).is_none(),
            "gamma == 1 must reject");
}

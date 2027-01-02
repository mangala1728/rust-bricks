// ## Map
// Role: 2D Nelder-Mead simplex reflection, expansion, and contraction transforms
// Inputs: p1, p2, p_worst: [f64; 2], alpha, gamma: f64
// Outputs: Option<[f64; 2]> (new_point)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 1
/// @domain: alpha (0.0..)
///
/// Compute the reflection point of a 2‑D simplex.
///
/// * `p1`, `p2` – the two best vertices (must be finite)
/// * `p_worst` – the worst vertex (must be finite)
/// * `alpha` – reflection coefficient, must be > 0
///
/// Returns `Some([x_r, y_r])` on success, otherwise `None`.
pub fn math_simplex_2d_reflect(
    p1: [f64; 2],
    p2: [f64; 2],
    p_worst: [f64; 2],
    alpha: f64,
) -> Option<[f64; 2]> {
    // guard α
    if !alpha.is_finite() || alpha <= 0.0 {
        return None;
    }
    // guard points
    if !(p1[0].is_finite() && p1[1].is_finite()
        && p2[0].is_finite() && p2[1].is_finite()
        && p_worst[0].is_finite() && p_worst[1].is_finite())
    {
        return None;
    }

    // centroid of the two best points
    let x0 = [(p1[0] + p2[0]) * 0.5, (p1[1] + p2[1]) * 0.5];

    // reflection
    let xr = [
        x0[0] + alpha * (x0[0] - p_worst[0]),
        x0[1] + alpha * (x0[1] - p_worst[1]),
    ];

    Some(xr)
}

/// @outputs: 1
/// @domain: gamma (1.0..)
///
/// Compute the expansion point of a 2‑D simplex.
///
/// * `x0` – centroid of the best vertices (must be finite)
/// * `xr` – reflection point (must be finite)
/// * `gamma` – expansion coefficient, must be > 1
///
/// Returns `Some([x_e, y_e])` on success, otherwise `None`.
pub fn math_simplex_2d_expand(
    x0: [f64; 2],
    xr: [f64; 2],
    gamma: f64,
) -> Option<[f64; 2]> {
    // guard γ
    if !gamma.is_finite() || gamma <= 1.0 {
        return None;
    }
    // guard points
    if !(x0[0].is_finite() && x0[1].is_finite()
        && xr[0].is_finite() && xr[1].is_finite())
    {
        return None;
    }

    // expansion
    let xe = [
        x0[0] + gamma * (xr[0] - x0[0]),
        x0[1] + gamma * (xr[1] - x0[1]),
    ];

    Some(xe)
}

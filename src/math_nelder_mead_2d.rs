// ## Map
// Role: 2D Nelder-Mead simplex reflection, expansion, and contraction transforms
// Inputs: p1, p2, p_worst: [f64; 2], alpha, gamma: f64
// Outputs: Option<[f64; 2]> (new_point)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 1
/// @domain: p1 finite, p2 finite, p_worst finite, alpha (0.0..=f64::INFINITY)
pub fn math_simplex_2d_reflect(
    p1: [f64; 2],
    p2: [f64; 2],
    p_worst: [f64; 2],
    alpha: f64,
) -> Option<[f64; 2]> {
    // guard: alpha must be > 0 and all coordinates finite
    if alpha <= 0.0
        || !p1.iter().all(|v| v.is_finite())
        || !p2.iter().all(|v| v.is_finite())
        || !p_worst.iter().all(|v| v.is_finite())
    {
        return None;
    }

    // centroid of the two best points
    let x0 = [
        (p1[0] + p2[0]) * 0.5,
        (p1[1] + p2[1]) * 0.5,
    ];

    // reflection point
    let xr = [
        x0[0] + alpha * (x0[0] - p_worst[0]),
        x0[1] + alpha * (x0[1] - p_worst[1]),
    ];

    Some(xr)
}

/// @outputs: 1
/// @domain: x0 finite, xr finite, gamma (1.0..=f64::INFINITY)
pub fn math_simplex_2d_expand(
    x0: [f64; 2],
    xr: [f64; 2],
    gamma: f64,
) -> Option<[f64; 2]> {
    // guard: gamma must be > 1 and all coordinates finite
    if gamma <= 1.0
        || !x0.iter().all(|v| v.is_finite())
        || !xr.iter().all(|v| v.is_finite())
    {
        return None;
    }

    // expansion point
    let xe = [
        x0[0] + gamma * (xr[0] - x0[0]),
        x0[1] + gamma * (xr[1] - x0[1]),
    ];

    Some(xe)
}

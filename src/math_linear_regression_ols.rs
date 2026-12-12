// ## Map
// Role: Ordinary Least Squares (OLS) 1D linear regression with slope, intercept, and R-squared
// Inputs: x: &[f64], y: &[f64]
// Outputs: Option<(f64, f64, f64)> (slope, intercept, r_squared)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 3
/// @domain: x.len() [2..]   // at least two points
/// @domain: x.len() == y.len()
/// @domain: all values finite
///
/// Computes the ordinary‑least‑squares fit for a set of points (x_i, y_i).
/// Returns `None` when the input does not satisfy the domain guards
/// (too few points, length mismatch, non‑finite numbers, or zero variance in x).
pub fn math_linear_regression_ols(
    x: &[f64],
    y: &[f64],
) -> Option<(f64, f64, f64)> {
    // ----- domain guard (line 1) -----
    if x.len() < 2 || x.len() != y.len() {
        return None;
    }

    // ----- finite‑value guard -----
    if !x.iter().all(|v| v.is_finite()) || !y.iter().all(|v| v.is_finite()) {
        return None;
    }

    // ----- means -----
    let n = x.len() as f64;
    let sum_x = x.iter().copied().fold(0.0_f64, |a, b| a + b);
    let sum_y = y.iter().copied().fold(0.0_f64, |a, b| a + b);
    let mean_x = sum_x / n;
    let mean_y = sum_y / n;

    // ----- sums of squares & cross‑product -----
    let mut ss_xx = 0.0_f64;
    let mut ss_yy = 0.0_f64;
    let mut ss_xy = 0.0_f64;

    for (&xi, &yi) in x.iter().zip(y.iter()) {
        let dx = xi - mean_x;
        let dy = yi - mean_y;
        ss_xx += dx * dx;
        ss_yy += dy * dy;
        ss_xy += dx * dy;
    }

    // ----- variance guard for x -----
    if ss_xx <= 1e-14 {
        return None;
    }

    // ----- slope, intercept, R² -----
    let slope = ss_xy / ss_xx;
    let intercept = mean_y - slope * mean_x;
    let r2 = if ss_yy <= 1e-14 {
        1.0
    } else {
        (ss_xy * ss_xy) / (ss_xx * ss_yy)
    };

    Some((slope, intercept, r2))
}

// ## Map
// Role: Ordinary Least Squares (OLS) 1D linear regression with slope, intercept, and R-squared
// Inputs: x: &[f64], y: &[f64]
// Outputs: Option<(f64, f64, f64)> (slope, intercept, r_squared)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 3
pub fn math_linear_regression_ols(x: &[f64], y: &[f64]) -> Option<(f64, f64, f64)> {
    // domain guard – length & pairing
    if x.len() < 2 || x.len() != y.len() {
        return None;
    }

    // first pass: sums & finite check
    let mut sum_x = 0.0_f64;
    let mut sum_y = 0.0_f64;
    for (&xi, &yi) in x.iter().zip(y.iter()) {
        if !xi.is_finite() || !yi.is_finite() {
            return None;
        }
        sum_x += xi;
        sum_y += yi;
    }

    let n = x.len() as f64;
    let mean_x = sum_x / n;
    let mean_y = sum_y / n;

    // second pass: sum of squares & cross‑product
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

    // variance guard for x
    if ss_xx <= 1e-14 {
        return None;
    }

    let slope = ss_xy / ss_xx;
    let intercept = mean_y - slope * mean_x;
    let r2 = if ss_yy <= 1e-14 {
        1.0
    } else {
        (ss_xy * ss_xy) / (ss_xx * ss_yy)
    };

    Some((slope, intercept, r2))
}

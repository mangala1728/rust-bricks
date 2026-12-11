// ## Map
// Role: 2x2 Symmetric positive-definite matrix Cholesky decomposition (A = L * L^T)
// Inputs: a, b, c: f64 (Matrix: [[a, b], [b, c]])
// Outputs: Option<(f64, f64, f64)> (l11, l21, l22)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 3
/// @domain: a [1e-12..1e12]
/// @domain: b [-1e12..1e12]
/// @domain: c [1e-12..1e12]
pub fn math_cholesky_decompose_2x2(
    a: f64,
    b: f64,
    c: f64,
) -> Option<(f64, f64, f64)> {
    // ---------- domain guards ----------
    if !(1e-12..=1e12).contains(&a) || !( -1e12..=1e12).contains(&b) || !(1e-12..=1e12).contains(&c) {
        return None;
    }
    // ---------- finite‑value guards ----------
    if !a.is_finite() || !b.is_finite() || !c.is_finite() {
        return None;
    }
    // ---------- positive‑definiteness checks ----------
    if a <= 0.0 {
        return None;
    }
    let det = a * c - b * b;
    if det <= 0.0 {
        return None;
    }

    // ---------- compute Cholesky factors ----------
    let l11 = a.sqrt();
    let l21 = b / l11;
    let d22 = c - l21 * l21;
    if d22 <= 0.0 {
        return None;
    }
    let l22 = d22.sqrt();

    Some((l11, l21, l22))
}

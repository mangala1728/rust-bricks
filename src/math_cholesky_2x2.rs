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
    // ---- domain guards -------------------------------------------------------
    if !(a >= 1e-12 && a <= 1e12) { return None; }
    if !(b >= -1e12 && b <= 1e12) { return None; }
    if !(c >= 1e-12 && c <= 1e12) { return None; }
    if !a.is_finite() || !b.is_finite() || !c.is_finite() { return None; }

    // ---- positive‑definiteness checks ----------------------------------------
    if a <= 0.0 { return None; }                     // leading principal minor
    let det = a * c - b * b;
    if det <= 0.0 { return None; }                   // full determinant

    // ---- compute Cholesky factors --------------------------------------------
    let l11 = a.sqrt();                              // √a
    let l21 = b / l11;                               // b / √a
    let d22 = c - l21 * l21;                         // Schur complement
    if d22 <= 0.0 { return None; }
    let l22 = d22.sqrt();                            // √(c - l21²)

    Some((l11, l21, l22))
}

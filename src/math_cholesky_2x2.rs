// ## Map
// Role: 2x2 Symmetric positive‑definite matrix Cholesky decomposition (A = L * Lᵀ)
// Inputs: a, b, c: f64 (Matrix: [[a, b], [b, c]])
// Outputs: Option<(f64, f64, f64)> (l11, l21, l22)
// Invariants: 0 external dependencies, line‑1 domain guard, functions ≤ 60 lines

/// @outputs: 3
/// @domain: a > 0.0
///
/// Returns the lower‑triangular Cholesky factor `L` of the symmetric
/// positive‑definite matrix `[[a, b], [b, c]]`.
///
/// The result is `Some((l11, l21, l22))` where
///

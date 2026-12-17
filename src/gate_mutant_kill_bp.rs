// ## Map
// Role: mutant kill rate in basis points, floor division, integer only
// Inputs: killed: u32, total: u32
// Outputs: Option<u32> basis points in [0..10000]
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: killed [0..1000000]
/// @domain: total [1..1000000]
///
/// Returns the kill‑rate expressed in basis points (bp, where 10000 bp = 100 %).
/// The calculation is performed with integer arithmetic and the result is
/// truncated (floor division). Invalid inputs yield `None`.
pub fn mutant_kill_bp(killed: u32, total: u32) -> Option<u32> {
    // Guard: domain checks
    if killed > 1_000_000 || total > 1_000_000 || total == 0 {
        return None;
    }
    // Guard: logical consistency
    if killed > total {
        return None;
    }

    // Safe 64‑bit arithmetic to avoid overflow, then floor division.
    let bp = (killed as u64 * 10_000u64 / total as u64) as u32;
    Some(bp)
}

// ## Map
// Role: mutant kill rate in basis points, floor division, integer only
// Inputs: killed: u32, total: u32
// Outputs: Option<u32> basis points in [0..10000]
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: killed [0..1000000]
/// @domain: total [1..1000000]
pub fn mutant_kill_bp(killed: u32, total: u32) -> Option<u32> {
    // Guard: parameters must be within declared domains and total must be non‑zero
    if killed > 1_000_000 || total < 1 || total > 1_000_000 {
        return None;
    }
    // Guard: killed cannot exceed total
    if killed > total {
        return None;
    }
    // Compute floor division in basis points (10 000 bp = 100 %)
    let bp = (killed as u64 * 10_000u64 / total as u64) as u32;
    Some(bp)
}

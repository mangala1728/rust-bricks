// ## Map
// Role: mutant kill rate in basis points, floor division, integer only
// Inputs: killed: u32, total: u32
// Outputs: Option<u32> basis points in [0..10000]
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 2
/// @domain: killed [0..1000000]
/// @domain: total [1..1000000]
pub fn mutant_kill_bp(killed: u32, total: u32) -> Option<u32> {
    if killed > 1_000_000 || total < 1 || total > 1_000_000 || killed > total {
        return None;
    }

    let basis_points = (killed as u64 * 10_000 / total as u64) as u32;
    Some(basis_points)
}

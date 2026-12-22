// ## Map
// Role: classify consecutive-failure streak against freeze limit
// Inputs: streak: u32, limit: u32
// Outputs: Option<u32> 0=ok, 1=warn (within 2 of limit), 2=frozen
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 3
/// @domain: streak [0..1000000]
/// @domain: limit [1..1000000]
///
/// Returns `None` if any argument is out of its domain or if `limit == 0`.
/// Otherwise returns:
/// * `Some(2)` when `streak >= limit` (frozen)
/// * `Some(1)` when `streak + 2 >= limit` (warning)
/// * `Some(0)` otherwise (ok)
pub fn pressure_streak_level(streak: u32, limit: u32) -> Option<u32> {
    // @safety-proof: pure integer checks, no overflow thanks to domain guard
    if limit == 0
        || streak > 1_000_000
        || limit > 1_000_000
    {
        return None;
    }

    if streak >= limit {
        Some(2)
    } else if streak
        .checked_add(2)
        .map_or(false, |s_plus| s_plus >= limit)
    {
        Some(1)
    } else {
        Some(0)
    }
}

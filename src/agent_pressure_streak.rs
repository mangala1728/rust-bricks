// ## Map
// Role: classify consecutive-failure streak against freeze limit
// Inputs: streak: u32, limit: u32
// Outputs: Option<u32> 0=ok, 1=warn (within 2 of limit), 2=frozen
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: streak [0..1000000]
/// @domain: limit [1..1000000]
pub fn pressure_streak_level(streak: u32, limit: u32) -> Option<u32> {
    // ---- domain guards -------------------------------------------------------
    if streak > 1_000_000 || limit == 0 || limit > 1_000_000 {
        return None;
    }

    // ---- frozen -------------------------------------------------------------
    if streak >= limit {
        return Some(2);
    }

    // ---- warning (within two rounds of freeze) -----------------------------
    // safe because `streak < limit` from the previous guard
    if limit - streak <= 2 {
        return Some(1);
    }

    // ---- normal -------------------------------------------------------------
    Some(0)
}

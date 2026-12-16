// ## Map
// Role: classify projected GitHub Actions usage against free quota
// Inputs: used_minutes, quota_minutes, projected_extra_minutes (all u32 minutes)
// Outputs: Option<u8> verdict (0=ok, 1=watch, 2=warn-slow-down, 3=exhausted)
// Invariants: 0 external dependencies, integer math only, no recursion, no static mut

/// @outputs: 1
/// @domain: used_minutes [0..100000]
/// @domain: quota_minutes [1..100000]
/// @domain: projected_extra_minutes [0..100000]
pub fn actions_budget_verdict(
    used_minutes: u32,
    quota_minutes: u32,
    projected_extra_minutes: u32,
) -> Option<u8> {
    // ---- Domain guards -------------------------------------------------------
    if used_minutes > 100_000 {
        return None;
    }
    if quota_minutes == 0 || quota_minutes > 100_000 {
        return None;
    }
    if projected_extra_minutes > 100_000 {
        return None;
    }

    // ---- Compute total usage (u64 to avoid overflow) ------------------------
    let total: u64 = used_minutes as u64 + projected_extra_minutes as u64;
    let quota: u64 = quota_minutes as u64;

    // ---- Integer‑only percentage comparison ----------------------------------
    let total_times_100 = total * 100;
    let quota_times_50 = quota * 50;
    let quota_times_80 = quota * 80;

    // ---- Verdict selection (nesting depth ≤ 2) -------------------------------
    if total_times_100 < quota_times_50 {
        Some(0) // < 50%
    } else if total_times_100 <= quota_times_80 {
        Some(1) // 50% … 80%
    } else if total < quota {
        Some(2) // 80% … < 100%
    } else {
        Some(3) // ≥ 100%
    }
}

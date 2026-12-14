//! ## Map
//! - Role: Pure 09-contract Stage 6 Progressive MVP Ladder & Stage 7 Forward Screen-Time Tiering.
//! - Inputs: Ladder level [0..4], 5-sigma history counts, execution mode, and asset screen-time metrics.
//! - Outputs: L2 bypass decision, next ladder stage, and Stage 7 asset investment tier.
//! - Invariants: Zero unsafe, zero global mutables, zero unwrap, zero recursion, nesting <= 2.

/// @outputs: 1
/// @domain: historical_samples [0..100000]
/// @domain: fty_passes [0..100000]
pub fn can_bypass_l2_skeleton(
    is_low_risk_simple: bool,
    historical_samples: usize,
    fty_passes: usize,
    blind_test_passed: bool,
) -> Result<bool, String> {
    if historical_samples > 100_000 || fty_passes > 100_000 {
        return Err("sample count out of domain [0..100000]".to_string());
    }
    if fty_passes > historical_samples {
        return Err("fty_passes cannot exceed historical_samples".to_string());
    }
    Ok(is_low_risk_simple && blind_test_passed && historical_samples >= 30 && fty_passes * 100 >= 95 * historical_samples)
}

/// @outputs: 1
/// @domain: current_level [0..4]
pub fn next_ladder_stage(
    current_level: u8,
    passed: bool,
    mode: &str,
    is_s1_critical: bool,
    bypass_l2: bool,
) -> Result<&'static str, String> {
    if current_level > 4 {
        return Err(format!("current_level out of domain [0..4]: {current_level}"));
    }
    if !matches!(mode, "auto" | "director") {
        return Err(format!("Unknown mode '{mode}' (expected auto|director)"));
    }
    if !passed {
        return Ok("ROLLBACK_L0");
    }
    if mode == "director" && (current_level == 1 || current_level == 2) {
        return Ok("PAUSE_DIRECTOR");
    }
    if mode == "auto" && is_s1_critical && current_level == 1 {
        return Ok("PAUSE_DIRECTOR");
    }
    let nxt = match current_level {
        0 => "L1",
        1 => if bypass_l2 { "L3" } else { "L2" },
        2 => "L3",
        3 => "L4",
        _ => "DONE",
    };
    Ok(nxt)
}

/// @outputs: 1
/// @domain: shot_count [0..10000]
/// @domain: total_sec [0.0..86400.0]
/// @domain: sequel_weight [0.5..10.0]
pub fn classify_asset_tier(
    has_proper_name: bool,
    shot_count: usize,
    total_sec: f64,
    sequel_weight: f64,
) -> Result<&'static str, String> {
    if shot_count > 10_000 || !total_sec.is_finite() || !sequel_weight.is_finite() {
        return Err("Non-finite or out-of-domain screen-time metric".to_string());
    }
    if !(0.0..=86400.0).contains(&total_sec) || !(0.5..=10.0).contains(&sequel_weight) {
        return Err("total_sec [0..86400] or sequel_weight [0.5..10.0] out of domain".to_string());
    }
    if has_proper_name && (shot_count >= 5 || total_sec >= 15.0 || sequel_weight >= 2.0) {
        return Ok("TIER_A_3D_TWIN");
    }
    if !has_proper_name && shot_count >= 2 {
        return Ok("CROWD_POOL_ERA_LOCKED");
    }
    Ok("TIER_BC_LORA_REF2VA")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_mvp_ladder_and_tier_bricks() {
        assert_eq!(can_bypass_l2_skeleton(true, 30, 29, true), Ok(true));
        assert_eq!(can_bypass_l2_skeleton(true, 20, 20, true), Ok(false));
        assert!(can_bypass_l2_skeleton(true, 10, 11, true).is_err());
        assert_eq!(next_ladder_stage(1, true, "auto", false, true), Ok("L3"));
        assert_eq!(next_ladder_stage(1, true, "director", false, false), Ok("PAUSE_DIRECTOR"));
        assert_eq!(next_ladder_stage(2, false, "auto", false, false), Ok("ROLLBACK_L0"));
        assert!(next_ladder_stage(5, true, "auto", false, false).is_err());
        assert_eq!(classify_asset_tier(true, 5, 10.0, 1.0), Ok("TIER_A_3D_TWIN"));
        assert_eq!(classify_asset_tier(false, 2, 4.0, 1.0), Ok("CROWD_POOL_ERA_LOCKED"));
        assert_eq!(classify_asset_tier(true, 2, 5.0, 1.0), Ok("TIER_BC_LORA_REF2VA"));
        assert!(classify_asset_tier(true, 1, 5.0, 0.1).is_err());
    }
}

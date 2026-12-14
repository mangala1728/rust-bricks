//! ## Map
//! - Role: Pure 09-contract Stage 3 High-Gradient Skill Distiller & Zero-Gradient Wall detector.
//! - Inputs: FTY pass rates, delta thresholds, routing flags, and consecutive fail counts.
//! - Outputs: Gradient leap verdict, L1 sparse routing target, Zero-Gradient Wall alert, Weight Decay status.
//! - Invariants: Zero unsafe, zero global mutables, zero unwrap, zero recursion, nesting <= 2.

/// @outputs: 2
/// @domain: prev_fty [0.0..1.0]
/// @domain: curr_fty [0.0..1.0]
/// @domain: min_delta [0.05..1.0]
pub fn evaluate_gradient_leap(prev_fty: f64, curr_fty: f64, min_delta: f64) -> Result<(f64, bool), String> {
    if !prev_fty.is_finite() || !curr_fty.is_finite() || !min_delta.is_finite() {
        return Err("Non-finite FTY or min_delta".to_string());
    }
    if !(0.0..=1.0).contains(&prev_fty) || !(0.0..=1.0).contains(&curr_fty) || !(0.05..=1.0).contains(&min_delta) {
        return Err("FTY [0.0..1.0] or min_delta [0.05..1.0] out of domain".to_string());
    }
    let raw_delta = curr_fty - prev_fty;
    let is_leap = raw_delta >= min_delta;
    let rounded = (raw_delta * 10000.0).round() / 10000.0;
    let delta_y = if rounded == 0.0 { 0.0 } else { rounded };
    Ok((delta_y, is_leap))
}

/// @outputs: 1
pub fn route_distillation_target(is_mechanical: bool, is_single_term: bool, fits_existing_skill: bool) -> &'static str {
    if is_mechanical {
        return "HOOK";
    }
    if is_single_term {
        return "ENGINE_DICTIONARY";
    }
    if fits_existing_skill {
        return "SKILL_PATCH";
    }
    "NEW_SKILL"
}

/// @outputs: 1
/// @domain: recent_passes [0..1000]
/// @domain: recent_total [1..1000]
/// @domain: consecutive_rounds [0..1000]
pub fn detect_zero_gradient_wall(recent_passes: usize, recent_total: usize, consecutive_rounds: usize) -> Result<bool, String> {
    if recent_passes > 1000 || !(1..=1000).contains(&recent_total) || consecutive_rounds > 1000 {
        return Err("Zero-gradient parameter out of domain".to_string());
    }
    if recent_passes > recent_total {
        return Err("recent_passes cannot exceed recent_total".to_string());
    }
    Ok(consecutive_rounds >= 3 && recent_passes * 2 < recent_total)
}

/// @outputs: 1
pub fn evaluate_weight_decay(baseline_pass: bool, without_skill_pass: bool) -> &'static str {
    if baseline_pass && without_skill_pass {
        return "OBSOLETE_ABSORBED";
    }
    if baseline_pass {
        return "KEEP_ACTIVE";
    }
    "NEEDS_REPAIR"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_exam_distiller_bricks() {
        assert_eq!(evaluate_gradient_leap(0.2, 0.9, 0.35), Ok((0.7, true)));
        assert_eq!(evaluate_gradient_leap(0.8, 0.9, 0.35), Ok((0.1, false)));
        assert_eq!(evaluate_gradient_leap(0.0, 0.04996, 0.05), Ok((0.05, false)));
        assert!(evaluate_gradient_leap(1.5, 0.9, 0.35).is_err());
        assert_eq!(route_distillation_target(true, true, true), "HOOK");
        assert_eq!(route_distillation_target(false, true, true), "ENGINE_DICTIONARY");
        assert_eq!(route_distillation_target(false, false, true), "SKILL_PATCH");
        assert_eq!(route_distillation_target(false, false, false), "NEW_SKILL");
        assert_eq!(detect_zero_gradient_wall(1, 4, 3), Ok(true));
        assert_eq!(detect_zero_gradient_wall(2, 4, 3), Ok(false));
        assert!(detect_zero_gradient_wall(5, 4, 3).is_err());
        assert_eq!(evaluate_weight_decay(true, true), "OBSOLETE_ABSORBED");
        assert_eq!(evaluate_weight_decay(true, false), "KEEP_ACTIVE");
        assert_eq!(evaluate_weight_decay(false, false), "NEEDS_REPAIR");
    }
}

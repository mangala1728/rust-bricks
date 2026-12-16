// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/four_corner_triage — Four-Corner & Two-Corner Paired Challenge Triage Brick (White-Box v3)
// - Inputs: Paired inside/outside verdicts, delta band compliance, pool IDs, rotation counters, synthetic counts
// - Outputs: Deterministic automated 3-way+conditional triage verdict, pool isolation check, blind offset, rotation check
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2 (R09-3), <= 60 lines/fn.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fc4TriageVerdict {
    Pass,
    RepairSystem,
    RecalibrateThreshold,
    SpecOrSampleInvalid,
    ConditionalFault,
}

/// Automated triage state machine for Four-Corner / Two-Corner paired calibration (no manual choice).
/// @outputs: 5
pub fn fc4_triage_verdict(
    golden_pass: bool,
    inner_pass: bool,
    outer_reject: bool,
    within_delta_band: bool,
    spec_match: bool,
    subset_only: bool,
) -> Fc4TriageVerdict {
    if !spec_match || !within_delta_band {
        return Fc4TriageVerdict::SpecOrSampleInvalid;
    }
    if !golden_pass {
        return Fc4TriageVerdict::RepairSystem;
    }
    if subset_only {
        return Fc4TriageVerdict::ConditionalFault;
    }
    if !inner_pass || !outer_reject {
        return Fc4TriageVerdict::RecalibrateThreshold;
    }
    Fc4TriageVerdict::Pass
}

/// Verifies that the Four-Corner sample pool is strictly disjoint from the Wilson large-sample pool.
/// @outputs: 2
pub fn fc4_check_pool_isolation(four_corner_ids: &[&str], wilson_pool_ids: &[&str]) -> bool {
    let limit = four_corner_ids.len().min(10_000);
    let mut i = 0usize;
    while i < limit {
        let id = four_corner_ids[i].trim();
        if !id.is_empty() && wilson_pool_ids.iter().any(|w| w.trim() == id) {
            return false;
        }
        i += 1;
    }
    true
}

/// Computes unrevealed blind boundary offset (`multiplier * delta`) to defeat hardcoded +-10% gaming.
/// @outputs: 2
/// @domain: delta [0.0001..100000.0]
/// @domain: multiplier [1.01..5.0]
pub fn fc4_blind_offset(delta: f64, multiplier: f64) -> Option<f64> {
    if !delta.is_finite() || !multiplier.is_finite()
        || delta < 0.0001 || delta > 100_000.0
        || multiplier < 1.01 || multiplier > 5.0
    {
        return None;
    }
    Some(delta * multiplier)
}

/// Checks whether fixed challenge samples must be rotated to prevent overfitting/aging.
/// @outputs: 2
/// @domain: calibration_count [0..10000]
/// @domain: max_calibrations [1..10000]
pub fn fc4_needs_rotation(
    calibration_count: u32,
    max_calibrations: u32,
    expired: bool,
    spec_changed: bool,
) -> bool {
    if calibration_count > 10_000 || max_calibrations < 1 || max_calibrations > 10_000 {
        return true;
    }
    expired || spec_changed || calibration_count >= max_calibrations
}

/// Enforces minimum active synthetic adversarial sample quota against survivorship bias.
/// @outputs: 2
/// @domain: synthetic_count [0..100000]
/// @domain: total_count [1..100000]
/// @domain: min_ratio [0.0..1.0]
pub fn fc4_check_synthetic_quota(synthetic_count: usize, total_count: usize, min_ratio: f64) -> bool {
    if total_count < 1 || total_count > 100_000 || !min_ratio.is_finite() || min_ratio < 0.0 || min_ratio > 1.0 {
        return false;
    }
    if synthetic_count > total_count {
        return false;
    }
    (synthetic_count as f64) / (total_count as f64) >= min_ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_fc4_triage_verdicts() {
        assert_eq!(fc4_triage_verdict(true, true, true, true, true, false), Fc4TriageVerdict::Pass);
        assert_eq!(fc4_triage_verdict(false, true, true, true, true, false), Fc4TriageVerdict::RepairSystem);
        assert_eq!(fc4_triage_verdict(true, false, true, true, true, false), Fc4TriageVerdict::RecalibrateThreshold);
        assert_eq!(fc4_triage_verdict(true, true, false, true, true, false), Fc4TriageVerdict::RecalibrateThreshold);
        assert_eq!(fc4_triage_verdict(true, true, true, false, true, false), Fc4TriageVerdict::SpecOrSampleInvalid);
        assert_eq!(fc4_triage_verdict(true, true, true, true, false, false), Fc4TriageVerdict::SpecOrSampleInvalid);
        assert_eq!(fc4_triage_verdict(true, true, true, true, true, true), Fc4TriageVerdict::ConditionalFault);
    }

    /// @outputs: 1
    #[test]
    fn test_fc4_pool_isolation_and_blind_offset() {
        assert!(fc4_check_pool_isolation(&["FC-1", "FC-2"], &["WIL-1", "WIL-2"]));
        assert!(!fc4_check_pool_isolation(&["FC-1", "WIL-1"], &["WIL-1", "WIL-2"]));
        assert!(!fc4_check_pool_isolation(&[" FC-1 ", "WIL-2"], &["WIL-1", "WIL-2 "]));
        assert!((fc4_blind_offset(0.5, 1.2).unwrap_or(0.0) - 0.6).abs() < 1e-9);
        assert!(fc4_blind_offset(0.0, 1.2).is_none());
        assert!(fc4_blind_offset(0.5, 0.9).is_none());
        assert!(fc4_blind_offset(f64::NAN, 1.2).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_fc4_rotation_and_synthetic_quota() {
        assert!(!fc4_needs_rotation(5, 10, false, false));
        assert!(fc4_needs_rotation(10, 10, false, false));
        assert!(fc4_needs_rotation(1, 10, true, false));
        assert!(fc4_needs_rotation(1, 10, false, true));
        assert!(fc4_needs_rotation(1, 0, false, false));
        assert!(fc4_check_synthetic_quota(2, 4, 0.25));
        assert!(!fc4_check_synthetic_quota(0, 4, 0.25));
        assert!(!fc4_check_synthetic_quota(5, 4, 0.25));
        assert!(!fc4_check_synthetic_quota(1, 0, 0.25));
    }
}

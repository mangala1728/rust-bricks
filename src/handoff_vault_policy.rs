// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/handoff_vault_policy — Pure Git-Handoff Option Clamping, Budget Thresholds, Vault Wipe Domain, & License Rate Policy
// - Inputs: Numeric config bounds, threshold CSV strings, usage percentages, wipe pass counts, exam pass/total counts
// - Outputs: Clamped options, sorted budget thresholds, budget alert levels, wipe pass validation, license pass verdicts
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

/// Clamps numeric handoff option into `[min, max]`, returning `None` if bounds are invalid (`min..=max` in `0..=1000`).
/// @outputs: 3
/// @domain: val [-1000000.0..1000000.0]
/// @domain: min [0.0..1000.0]
/// @domain: max [0.0..1000.0]
/// @domain: fallback [0.0..1000.0]
pub fn hv_clamp_option(val: f64, min: f64, max: f64, fallback: f64) -> Option<f64> {
    if !min.is_finite() || !max.is_finite() || min < 0.0 || max > 1000.0 || min > max || !fallback.is_finite() || fallback < 0.0 || fallback > 1000.0 {
        return None;
    }
    let eff = if val.is_finite() && val.abs() <= 1_000_000.0 { val } else if fallback.is_finite() { fallback } else { return None; };
    let clamped = eff.clamp(min, max);
    Some(if clamped == 0.0 { 0.0 } else { clamped })
}

/// Parses comma-separated budget thresholds (`1..=100`), defaulting to `[50, 70, 85]` when empty.
/// @outputs: 2
pub fn hv_parse_thresholds(raw: &str) -> Vec<u32> {
    let mut vals: Vec<u32> = raw
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .filter(|&v| (1..=100).contains(&v))
        .collect();
    if vals.is_empty() {
        return vec![50, 70, 85];
    }
    vals.sort_unstable();
    vals.dedup();
    vals
}

/// Evaluates the highest crossed budget threshold level (`0..=thresholds.len()`) for `percent`.
/// @outputs: 2
/// @domain: percent [0..100]
pub fn hv_eval_budget_level(percent: u32, thresholds: &[u32]) -> Option<u32> {
    if percent > 100 || thresholds.iter().any(|&t| t < 1 || t > 100) {
        return None;
    }
    let mut level = 0u32;
    for &t in thresholds {
        if percent >= t { level += 1; }
    }
    Some(level)
}

/// Validates secure wipe pass count within `[1..10]`.
/// @outputs: 2
/// @domain: passes [1..10]
pub fn hv_validate_wipe_passes(passes: u32) -> Result<u32, &'static str> {
    if !(1..=10).contains(&passes) {
        return Err("wipe passes must be in [1..10]");
    }
    Ok(passes)
}

/// Evaluates whether `pass_cnt / total_cnt` meets `min_rate_bp` (`0..=10000` basis points).
/// @outputs: 2
/// @domain: pass_cnt [0..100000]
/// @domain: total_cnt [1..100000]
/// @domain: min_rate_bp [0..10000]
pub fn hv_eval_license_rate(pass_cnt: u32, total_cnt: u32, min_rate_bp: u32) -> Option<bool> {
    if total_cnt < 1 || total_cnt > 100_000 || min_rate_bp > 10_000 || pass_cnt > total_cnt {
        return None;
    }
    let bp = ((pass_cnt as u64) * 10_000) / (total_cnt as u64);
    Some(bp >= (min_rate_bp as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_clamp_option_golden_and_invalid_bounds() {
        assert_eq!(hv_clamp_option(120.0, 0.0, 100.0, 30.0), Some(100.0));
        assert_eq!(hv_clamp_option(f64::NAN, 0.0, 100.0, 30.0), Some(30.0));
        assert!(hv_clamp_option(10.0, 50.0, 10.0, 10.0).is_none());
        assert!(hv_clamp_option(10.0, -1.0, 100.0, 10.0).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_thresholds_and_budget_level() {
        let th = hv_parse_thresholds("85, 50, 70, 50");
        assert_eq!(th, vec![50, 70, 85]);
        assert_eq!(hv_parse_thresholds("invalid"), vec![50, 70, 85]);
        assert_eq!(hv_eval_budget_level(49, &th), Some(0));
        assert_eq!(hv_eval_budget_level(70, &th), Some(2));
        assert!(hv_eval_budget_level(101, &th).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_wipe_passes_domain_guard() {
        assert_eq!(hv_validate_wipe_passes(3), Ok(3));
        assert!(hv_validate_wipe_passes(0).is_err());
        assert!(hv_validate_wipe_passes(11).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_license_rate_golden_and_bounds() {
        assert_eq!(hv_eval_license_rate(9, 10, 9000), Some(true));
        assert_eq!(hv_eval_license_rate(8, 10, 9000), Some(false));
        assert!(hv_eval_license_rate(11, 10, 9000).is_none());
        assert!(hv_eval_license_rate(0, 0, 9000).is_none());
    }
}

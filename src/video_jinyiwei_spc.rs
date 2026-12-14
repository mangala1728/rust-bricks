//! ## Map
//! - Role: Stage 1 Jinyiwei SPC/SQC telemetry, lifecycle state guard, and 8D completeness checks.
//! - Inputs: Run counts, sorted elapsed times, duration, lifecycle state names, and 8D markdown.
//! - Outputs: Wilson 95% CI, percentiles, RTF, transition validity booleans, and entity signals.
//! - Invariants: Zero external dependencies, zero recursion, nesting <= 2, bounded numeric domains.

/// @outputs: 1
/// @domain: passes [0..1000000000]
/// @domain: total [1..1000000000]
pub fn wilson_ci_95(passes: u64, total: u64) -> Option<(f64, f64)> {
    if total == 0 || total > 1_000_000_000 || passes > 1_000_000_000 || passes > total {
        return None;
    }
    let n = total as f64;
    let p = (passes as f64) / n;
    let z = 1.96_f64;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / denom;
    let half = (z * ((p * (1.0 - p) + z2 / (4.0 * n)) / n).sqrt()) / denom;
    let lo = ((center - half).max(0.0) * 10000.0).round() / 10000.0;
    let hi = ((center + half).min(1.0) * 10000.0).round() / 10000.0;
    Some((lo, hi))
}

/// @outputs: 1
/// @domain: pct [0.0..1.0]
pub fn percentile_sorted(sorted: &[f64], pct: f64) -> Option<f64> {
    if sorted.is_empty() || !pct.is_finite() || !(0.0..=1.0).contains(&pct) {
        return None;
    }
    if sorted.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let idx = ((sorted.len() - 1) as f64) * pct;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    let val = if lo == hi {
        sorted[lo]
    } else {
        sorted[lo] + (sorted[hi] - sorted[lo]) * (idx - (lo as f64))
    };
    let scaled = val * 1000.0;
    if !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1000.0)
}

/// @outputs: 1
/// @domain: elapsed_s [0.0..86400.0]
/// @domain: duration_s [0.01..86400.0]
pub fn compute_rtf(elapsed_s: f64, duration_s: f64) -> Option<f64> {
    if !elapsed_s.is_finite() || !(0.0..=86400.0).contains(&elapsed_s) {
        return None;
    }
    if !duration_s.is_finite() || !(0.01..=86400.0).contains(&duration_s) {
        return None;
    }
    Some(((elapsed_s / duration_s) * 1000.0).round() / 1000.0)
}

/// @outputs: 1
pub fn is_valid_lifecycle_transition(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("HOT", "DIGESTED")
            | ("HOT", "GOLDEN")
            | ("DIGESTED", "GOLDEN")
            | ("DIGESTED", "CLOSED_ARCHIVE")
    )
}

/// @outputs: 1
pub fn is_8d_report_filled(report_md: &str) -> bool {
    let low = report_md.to_ascii_lowercase();
    let codes = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"];
    let has_d1 = codes
        .iter()
        .any(|c| low.contains(&format!("[x] `[{c}]`")));
    let has_todo = low.contains("why 1: todo") || low.contains("why 2: todo") || low.contains("why 3: todo");
    has_d1 && !has_todo
}

/// @outputs: 1
/// @domain: distinct_prompts [0..1000000]
/// @domain: total_runs [1..1000000000]
/// @domain: pass_runs [0..1000000000]
pub fn classify_entity_signals(
    distinct_prompts: u64,
    total_runs: u64,
    pass_runs: u64,
) -> Option<(bool, bool)> {
    if distinct_prompts > 1_000_000
        || total_runs == 0
        || total_runs > 1_000_000_000
        || pass_runs > 1_000_000_000
        || pass_runs > total_runs
    {
        return None;
    }
    let fty = (pass_runs as f64) / (total_runs as f64);
    let signal_a = distinct_prompts >= 3 && fty < 0.5;
    let signal_b = total_runs >= 10;
    Some((signal_a, signal_b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_wilson_and_percentile_golden() {
        assert_eq!(wilson_ci_95(6, 7), Some((0.4869, 0.9743)));
        assert_eq!(wilson_ci_95(8, 7), None);
        assert_eq!(wilson_ci_95(0, 0), None);
        let vals = [10.0, 20.0, 30.0, 40.0];
        assert_eq!(percentile_sorted(&vals, 0.5), Some(25.0));
        assert_eq!(percentile_sorted(&vals, 0.95), Some(38.5));
        assert_eq!(percentile_sorted(&vals, 1.5), None);
        assert_eq!(compute_rtf(194.32, 3.041667), Some(63.886));
    }

    /// @outputs: 1
    #[test]
    fn test_lifecycle_and_8d_and_signals() {
        assert!(is_valid_lifecycle_transition("HOT", "DIGESTED"));
        assert!(is_valid_lifecycle_transition("DIGESTED", "CLOSED_ARCHIVE"));
        assert!(!is_valid_lifecycle_transition("HOT", "CLOSED_ARCHIVE"));
        assert!(!is_valid_lifecycle_transition("GOLDEN", "DIGESTED"));

        let filled = "## D1\n- [x] `[R6]` model\n## D4\n1. Why 1: low steps";
        let unfilled = "## D1\n- [ ] `[R6]` model\n## D4\n1. Why 1: TODO";
        assert!(is_8d_report_filled(filled));
        assert!(!is_8d_report_filled(unfilled));

        assert_eq!(classify_entity_signals(3, 5, 2), Some((true, false)));
        assert_eq!(classify_entity_signals(1, 10, 10), Some((false, true)));
    }
}

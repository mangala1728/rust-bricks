// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/stat_two_gate — Statistical 2-Gate Engine (Distribution Assumption + Murphy's Law)
// - Inputs: Continuous sigma/tolerance, proportion k/n/q/FNR/FPR, deployment cycle N, claim flags
// - Outputs: Deterministic Option<T> bounds, Murphy exposure, 3-zone sequential triage, and 2-gate verdict
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2 (R09-3), <= 60 lines/fn.

use crate::stat_gate_core::stat_beta_cdf_regularized;

/// Applies unknown-distribution penalty (`sigma*1.3`, `0.25*tol` linear shift) unless sample_n >= n_min AND raw failure log present.
/// @outputs: 2
/// @domain: sigma [0.0..1000000.0]
/// @domain: one_sided_tol [0.0..1000000.0]
pub fn stat2g_continuous_penalty(
    sigma: f64,
    one_sided_tol: f64,
    sample_n: u64,
    n_min: u64,
    raw_log_includes_failures: bool,
) -> Option<(f64, f64, bool)> {
    if !sigma.is_finite() || !one_sided_tol.is_finite() || sigma < 0.0 || one_sided_tol < 0.0 || sigma > 1_000_000.0 || one_sided_tol > 1_000_000.0 {
        return None;
    }
    let lift_ok = n_min >= 30 && sample_n >= n_min && raw_log_includes_failures;
    if lift_ok {
        return Some((sigma, 0.0, false));
    }
    Some((sigma * 1.3, 0.25 * one_sided_tol, true))
}

/// Computes one-sided Wilson score lower bound for proportion `k/n` using one-sided `z`.
/// @outputs: 2
/// @domain: k [0..1000000000]
/// @domain: n [1..1000000000]
/// @domain: z [0.5..4.0]
pub fn stat2g_wilson_onesided_lower(k: u64, n: u64, z: f64) -> Option<f64> {
    if n < 1 || n > 1_000_000_000 || k > n || !z.is_finite() || z < 0.5 || z > 4.0 {
        return None;
    }
    let nf = n as f64;
    let p = (k as f64) / nf;
    let z2 = z * z;
    let denom = 1.0 + z2 / nf;
    let center = (p + z2 / (2.0 * nf)) / denom;
    let half = (z * ((p * (1.0 - p) + z2 / (4.0 * nf)) / nf).sqrt()) / denom;
    Some((center - half).clamp(0.0, 1.0))
}

/// Computes one-sided Wilson score upper bound for proportion `k/n` using one-sided `z`.
/// @outputs: 2
/// @domain: k [0..1000000000]
/// @domain: n [1..1000000000]
/// @domain: z [0.5..4.0]
pub fn stat2g_wilson_onesided_upper(k: u64, n: u64, z: f64) -> Option<f64> {
    if n < 1 || n > 1_000_000_000 || k > n || !z.is_finite() || z < 0.5 || z > 4.0 {
        return None;
    }
    let nf = n as f64;
    let p = (k as f64) / nf;
    let z2 = z * z;
    let denom = 1.0 + z2 / nf;
    let center = (p + z2 / (2.0 * nf)) / denom;
    let half = (z * ((p * (1.0 - p) + z2 / (4.0 * nf)) / nf).sqrt()) / denom;
    Some((center + half).clamp(0.0, 1.0))
}

/// Computes exact one-sided Clopper-Pearson lower bound via bounded bisection on Beta CDF.
/// @outputs: 3
/// @domain: k [0..999999]
/// @domain: n [1..999999]
/// @domain: alpha [0.0001..0.49]
pub fn stat2g_clopper_pearson_lower(k: u64, n: u64, alpha: f64) -> Option<f64> {
    if n < 1 || n > 999_999 || k > n || !alpha.is_finite() || alpha < 0.0001 || alpha > 0.49 {
        return None;
    }
    if k == 0 {
        return Some(0.0);
    }
    let kf = k as f64;
    let nf = n as f64;
    let mut lo = 0.0f64;
    let mut hi = 1.0f64;
    let mut i = 0usize;
    while i < 80 {
        let mid = 0.5 * (lo + hi);
        let tail = stat_beta_cdf_regularized(mid, kf, nf - kf + 1.0)?;
        if tail < alpha { lo = mid; } else { hi = mid; }
        i += 1;
    }
    Some(0.5 * (lo + hi))
}

/// Computes minimum sample size mathematical deadlock line `ceil(z^2 * tau / (1 - tau))`.
/// @outputs: 2
/// @domain: tau [0.01..0.999]
/// @domain: z [0.5..4.0]
pub fn stat2g_min_sample_deadlock(tau: f64, z: f64) -> Option<u64> {
    if !tau.is_finite() || !z.is_finite() || tau < 0.01 || tau > 0.999 || z < 0.5 || z > 4.0 {
        return None;
    }
    Some(((z * z * tau) / (1.0 - tau)).ceil() as u64)
}

/// Computes escaped defect rate `P(Bad|Pass) = q*FNR / ((1-q)*(1-FPR) + q*FNR)`.
/// @outputs: 2
/// @domain: q_raw_bad [0.0..1.0]
/// @domain: fnr [0.0..1.0]
/// @domain: fpr [0.0..1.0]
pub fn stat2g_escaped_defect_rate(q_raw_bad: f64, fnr: f64, fpr: f64) -> Option<f64> {
    if !q_raw_bad.is_finite() || !fnr.is_finite() || !fpr.is_finite()
        || q_raw_bad < 0.0 || q_raw_bad > 1.0 || fnr < 0.0 || fnr > 1.0 || fpr < 0.0 || fpr > 1.0
    {
        return None;
    }
    let good_pass = (1.0 - q_raw_bad) * (1.0 - fpr);
    if good_pass == 0.0 {
        return if q_raw_bad > 0.0 && fnr > 0.0 { Some(1.0) } else { None };
    }
    let bad_pass = q_raw_bad * fnr;
    let denom = good_pass + bad_pass;
    Some((bad_pass / denom).clamp(0.0, 1.0))
}

/// Three-zone sequential triage using one-sided Wilson bounds against target `tau` (enforces `n >= n_deadlock`).
/// @outputs: 4
/// @domain: tau [0.01..0.999]
pub fn stat2g_sequential_triage(k: u64, n: u64, tau: f64, z: f64) -> Option<&'static str> {
    if !tau.is_finite() || tau < 0.01 || tau > 0.999 {
        return None;
    }
    let n_min = stat2g_min_sample_deadlock(tau, z)?;
    let lo = stat2g_wilson_onesided_lower(k, n, z)?;
    let hi = stat2g_wilson_onesided_upper(k, n, z)?;
    if hi < tau {
        return Some("REJECT_UPPER_BELOW_TAU");
    }
    if n >= n_min && lo >= tau {
        return Some("ACCEPT_LOWER_ABOVE_TAU");
    }
    Some("AMBIGUOUS_NEED_MORE_SAMPLES")
}

/// Computes cosmic Murphy exposure `1 - (1 - p)^N` using numerically stable `ln_1p`/`exp_m1`.
/// @outputs: 2
/// @domain: p_fail [0.0..1.0]
/// @domain: n_cycle [1..1000000000000]
pub fn stat2g_murphy_exposure(p_fail: f64, n_cycle: u64) -> Option<f64> {
    if !p_fail.is_finite() || p_fail < 0.0 || p_fail > 1.0 || n_cycle < 1 || n_cycle > 1_000_000_000_000 {
        return None;
    }
    if p_fail == 0.0 {
        return Some(0.0);
    }
    if p_fail == 1.0 {
        return Some(1.0);
    }
    let expo = -((n_cycle as f64) * (-p_fail).ln_1p()).exp_m1();
    Some(expo.clamp(0.0, 1.0))
}

/// Evaluates full 2-Gate policy rules (descriptive exemption, N-split check, Pass@1 requirement, irreversible block).
/// @outputs: 7
pub fn stat2g_evaluate_policy(
    descriptive_fact: bool,
    n_declared: u64,
    n_cycle: u64,
    irreversible_high_impact: bool,
    has_deterministic_or_human_signoff: bool,
    has_retry_yield_without_pass1: bool,
) -> &'static str {
    if irreversible_high_impact && !has_deterministic_or_human_signoff {
        return "FAIL_IRREVERSIBLE_STATS_INSUFFICIENT";
    }
    if descriptive_fact {
        return "EXEMPT_DESCRIPTIVE";
    }
    if n_cycle < 1 {
        return "FAIL_INVALID_CYCLE";
    }
    if n_declared < n_cycle {
        return "FAIL_N_SPLIT_VIOLATION";
    }
    if has_retry_yield_without_pass1 {
        return "FAIL_MISSING_PASS_AT_1";
    }
    "PASS_MECHANICAL_2GATE"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_stat2g_wilson_clopper_and_penalty() {
        let (se, sh, pen) = stat2g_continuous_penalty(1.0, 0.4, 10, 30, false).unwrap_or((0.0, 0.0, false));
        assert!(pen && (se - 1.3).abs() < 1e-9 && (sh - 0.1).abs() < 1e-9);
        assert!(stat2g_continuous_penalty(1.0, 0.4, 1, 1, true).unwrap_or((0.0, 0.0, false)).2);
        assert!(!stat2g_continuous_penalty(1.0, 0.4, 30, 30, true).unwrap_or((0.0, 0.0, true)).2);
        assert!(stat2g_continuous_penalty(-1.0, 0.4, 30, 30, true).is_none());
        let lo = stat2g_wilson_onesided_lower(90, 100, 1.28155157).unwrap_or(0.0);
        let hi = stat2g_wilson_onesided_upper(90, 100, 1.28155157).unwrap_or(0.0);
        assert!(lo > 0.84 && lo < 0.90 && hi > 0.90 && hi < 0.95);
        let cp = stat2g_clopper_pearson_lower(19, 20, 0.10).unwrap_or(0.0);
        assert!(cp > 0.75 && cp < 0.95);
        assert!(stat2g_wilson_onesided_lower(10, 5, 1.28).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_stat2g_murphy_and_escaped_defect() {
        let murphy = stat2g_murphy_exposure(1e-8, 1_000_000_000).unwrap_or(0.0);
        assert!((murphy - 0.9999546).abs() < 1e-4);
        assert_eq!(stat2g_murphy_exposure(0.0, 1_000_000), Some(0.0));
        assert_eq!(stat2g_murphy_exposure(1.0, 10), Some(1.0));
        assert!(stat2g_murphy_exposure(1.5, 10).is_none());
        let edr = stat2g_escaped_defect_rate(0.10, 0.20, 0.05).unwrap_or(0.0);
        assert!(edr > 0.02 && edr < 0.03);
        assert!(stat2g_escaped_defect_rate(0.0, 0.2, 1.0).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_stat2g_policy_and_sequential_triage() {
        assert_eq!(stat2g_evaluate_policy(true, 1, 1000, false, false, false), "EXEMPT_DESCRIPTIVE");
        assert_eq!(stat2g_evaluate_policy(true, 1, 1000, true, false, false), "FAIL_IRREVERSIBLE_STATS_INSUFFICIENT");
        assert_eq!(stat2g_evaluate_policy(false, 2, 1000, false, false, false), "FAIL_N_SPLIT_VIOLATION");
        assert_eq!(stat2g_evaluate_policy(false, 1000, 1000, true, false, false), "FAIL_IRREVERSIBLE_STATS_INSUFFICIENT");
        assert_eq!(stat2g_evaluate_policy(false, 100, 100, false, false, true), "FAIL_MISSING_PASS_AT_1");
        assert_eq!(stat2g_sequential_triage(14, 14, 0.90, 1.28155157), Some("AMBIGUOUS_NEED_MORE_SAMPLES"));
        assert_eq!(stat2g_sequential_triage(15, 15, 0.90, 1.28155157), Some("ACCEPT_LOWER_ABOVE_TAU"));
        assert_eq!(stat2g_sequential_triage(5, 50, 0.90, 1.28155157), Some("REJECT_UPPER_BELOW_TAU"));
    }

    /// @outputs: 1
    #[test]
    fn test_stat2g_external_reference_golden_bounds() {
        let cp_19_20 = stat2g_clopper_pearson_lower(19, 20, 0.05).unwrap_or(0.0);
        assert!(cp_19_20 > 0.783 && cp_19_20 < 0.785);
        let cp_10_10 = stat2g_clopper_pearson_lower(10, 10, 0.05).unwrap_or(0.0);
        assert!((cp_10_10 - 0.05_f64.powf(0.1)).abs() < 1e-6);
        assert_eq!(stat2g_clopper_pearson_lower(0, 10, 0.05), Some(0.0));
        let w_lo = stat2g_wilson_onesided_lower(56, 60, 1.64485363).unwrap_or(0.0);
        assert!(w_lo > 0.858 && w_lo < 0.865);
        let w_hi = stat2g_wilson_onesided_upper(0, 59, 1.64485363).unwrap_or(1.0);
        assert!(w_hi > 0.042 && w_hi < 0.045);
        assert_eq!(stat2g_min_sample_deadlock(0.90, 1.64485363), Some(25));
        let edr = stat2g_escaped_defect_rate(0.10, 0.05, 0.02).unwrap_or(0.0);
        assert!((edr - 0.005 / 0.887).abs() < 1e-9);
        let murphy = stat2g_murphy_exposure(0.01, 100).unwrap_or(0.0);
        assert!((murphy - (1.0 - 0.99_f64.powi(100))).abs() < 1e-9);
    }

    /// Regression tests for Experiment A defects Q4, Q5, and Q6.
    /// @outputs: 1
    #[test]
    fn test_exp_a_stat_two_gate_regressions() {
        // Q4: Clopper-Pearson domain aligned to Beta CDF 1_000_000 cap
        assert!(stat2g_clopper_pearson_lower(1, 999_999, 0.05).is_some());
        assert!(stat2g_clopper_pearson_lower(1, 1_000_000, 0.05).is_none());
        // Q5: escaped defect rate handles subnormal q*FNR when good_pass == 0.0
        assert_eq!(stat2g_escaped_defect_rate(1e-200, 1e-200, 1.0), Some(1.0));
        assert_eq!(stat2g_escaped_defect_rate(1.0, 1e-200, 0.5), Some(1.0));
        assert_eq!(stat2g_escaped_defect_rate(1.0, 0.0, 0.5), None);
        // Q6: non-descriptive policy rejects n_cycle == 0
        assert_eq!(stat2g_evaluate_policy(false, 0, 0, false, false, false), "FAIL_INVALID_CYCLE");
        assert_eq!(stat2g_evaluate_policy(false, 10, 0, false, false, false), "FAIL_INVALID_CYCLE");
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// Proves `stat2g_continuous_penalty` rejects invalid inputs and never reduces sigma.
    /// @outputs: 1
    #[kani::proof]
    fn kani_verify_stat2g_continuous_penalty_monotonic() {
        let (sigma, tol): (f64, f64) = (kani::any(), kani::any());
        let (sample_n, n_min): (u64, u64) = (kani::any(), kani::any());
        let raw_log: bool = kani::any();
        let res = stat2g_continuous_penalty(sigma, tol, sample_n, n_min, raw_log);
        let valid = sigma.is_finite() && tol.is_finite()
            && (0.0..=1_000_000.0).contains(&sigma) && (0.0..=1_000_000.0).contains(&tol);
        if !valid {
            assert!(res.is_none());
            return;
        }
        let Some((se, sh, pen)) = res else {
            // @safety-proof: valid domain checked above; Kani asserts unreachable None.
            assert!(false, "valid input returned None");
            return;
        };
        assert!(se.is_finite() && se >= sigma && sh.is_finite() && sh >= 0.0);
        if n_min < 30 || !raw_log || sample_n < n_min {
            assert!(pen);
        }
    }

    /// Proves `stat2g_escaped_defect_rate` totality and `[0.0, 1.0]` output bounds for all IEEE-754 inputs.
    /// @outputs: 1
    #[kani::proof]
    fn kani_verify_stat2g_escaped_defect_rate_total() {
        let (q, fnr, fpr): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
        let res = stat2g_escaped_defect_rate(q, fnr, fpr);
        let valid = q.is_finite() && fnr.is_finite() && fpr.is_finite()
            && (0.0..=1.0).contains(&q) && (0.0..=1.0).contains(&fnr) && (0.0..=1.0).contains(&fpr);
        if !valid {
            assert!(res.is_none());
            return;
        }
        let expect_some = (q > 0.0 && fnr > 0.0) || (q < 1.0 && fpr < 1.0);
        assert_eq!(res.is_some(), expect_some);
        if let Some(v) = res {
            assert!(v.is_finite() && (0.0..=1.0).contains(&v));
        }
    }

    /// Proves `stat2g_evaluate_policy` returns exact distinct policy failure codes in priority order.
    /// @outputs: 1
    #[kani::proof]
    fn kani_verify_stat2g_evaluate_policy_zero_cycle_and_irrev() {
        let desc: bool = kani::any();
        let (n_decl, n_cyc): (u64, u64) = (kani::any(), kani::any());
        let (irrev, signoff, retry_np1): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
        let b = stat2g_evaluate_policy(desc, n_decl, n_cyc, irrev, signoff, retry_np1).as_bytes();
        if irrev && !signoff {
            assert!(b[0] == b'F' && b[5] == b'I' && b[6] == b'R');
            return;
        }
        if desc { assert_eq!(b[0], b'E'); return; }
        if n_cyc == 0 {
            assert!(b[0] == b'F' && b[5] == b'I' && b[6] == b'N');
            return;
        }
        if n_decl < n_cyc {
            assert!(b[0] == b'F' && b[5] == b'N');
            return;
        }
        if retry_np1 {
            assert!(b[0] == b'F' && b[5] == b'M');
            return;
        }
        assert_eq!(b[0], b'P');
    }
}

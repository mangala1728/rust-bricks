//! ## Map
//! - Role: Stage 9 optical bidirectional Cpk math, real-camera tolerance band builder, and De-Gloss decision gate.
//! - Inputs: Metric means/stddevs, real-camera calibration samples, LSL/USL bounds, style flag, and degloss pass count.
//! - Outputs: Bidirectional Cpk, [LSL, USL] band tuple, optical state classification, and PASS/APPLY_DEGLOSS/RERENDER action.
//! - Invariants: Zero external dependencies; zero unwrap; stylized mode exempts USL over-sharpness; nesting <= 2.

/// @outputs: 1
/// @domain: mean [0.0..2e6]
/// @domain: std [1e-6..1e6]
/// @domain: lsl [0.0..2e6]
/// @domain: usl [0.0..2e6]
pub fn compute_bidirectional_cpk(mean: f64, std: f64, lsl: f64, usl: f64) -> Option<f64> {
    if !mean.is_finite() || !std.is_finite() || !lsl.is_finite() || !usl.is_finite() {
        return None;
    }
    if !(0.0..=2e6).contains(&mean) || !(1e-6..=1e6).contains(&std) || !(0.0..=2e6).contains(&lsl) || !(0.0..=2e6).contains(&usl) || usl <= lsl {
        return None;
    }
    let cpu = (usl - mean) / (3.0 * std);
    let cpl = (mean - lsl) / (3.0 * std);
    let cpk = cpu.min(cpl);
    let scaled = cpk * 1000.0;
    if !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1000.0)
}

/// @outputs: 1
/// @domain: k_sigma [0.5..6.0]
pub fn build_optical_band(samples: &[f64], k_sigma: f64) -> Option<(f64, f64)> {
    if !k_sigma.is_finite() || !(0.5..=6.0).contains(&k_sigma) || samples.len() < 2 {
        return None;
    }
    if samples.iter().any(|x| !x.is_finite() || !(0.0..=2e6).contains(x)) {
        return None;
    }
    let n = samples.len() as f64;
    let mean = samples.iter().sum::<f64>() / n;
    let var = samples.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    let std = var.sqrt().max(1e-4);
    let lsl = (mean - k_sigma * std).max(0.0);
    let usl = mean + k_sigma * std;
    let l_sc = lsl * 1000.0;
    let u_sc = usl * 1000.0;
    if !l_sc.is_finite() || !u_sc.is_finite() {
        return None;
    }
    Some((l_sc.round() / 1000.0, u_sc.round() / 1000.0))
}

/// @outputs: 1
/// @domain: val [0.0..2e6]
/// @domain: lsl [0.0..2e6]
/// @domain: usl [0.0..2e6]
pub fn classify_optical_state(val: f64, lsl: f64, usl: f64, is_stylized: bool) -> &'static str {
    if !val.is_finite() || !lsl.is_finite() || !usl.is_finite() {
        return "TOO_BLURRY";
    }
    if !(0.0..=2e6).contains(&val) || !(0.0..=2e6).contains(&lsl) || !(0.0..=2e6).contains(&usl) || usl <= lsl {
        return "TOO_BLURRY";
    }
    if val < lsl {
        return "TOO_BLURRY";
    }
    if val > usl && !is_stylized {
        return "PLASTIC_GLOSS";
    }
    "IN_BAND"
}

/// @outputs: 1
/// @domain: pass_count [0..10]
pub fn decide_degloss_action(state: &str, pass_count: u32) -> &'static str {
    if pass_count > 10 {
        return "RERENDER";
    }
    match state {
        "IN_BAND" => "PASS",
        "PLASTIC_GLOSS" => {
            if pass_count >= 2 {
                "RERENDER"
            } else {
                "APPLY_DEGLOSS"
            }
        }
        _ => "RERENDER",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_optical_cpk_and_degloss_gate() {
        let cpk = compute_bidirectional_cpk(50.0, 5.0, 35.0, 65.0);
        assert_eq!(cpk, Some(1.0));
        assert_eq!(compute_bidirectional_cpk(50.0, 0.0, 35.0, 65.0), None);
        assert_eq!(compute_bidirectional_cpk(f64::NAN, 5.0, 35.0, 65.0), None);

        let band = build_optical_band(&[10.0, 12.0, 14.0, 16.0], 2.0);
        assert_eq!(band, Some((7.836, 18.164)));
        assert_eq!(build_optical_band(&[10.0], 2.0), None);
        assert_eq!(build_optical_band(&[10.0, 12.0], 0.1), None);

        assert_eq!(classify_optical_state(5.0, 10.0, 80.0, false), "TOO_BLURRY");
        assert_eq!(classify_optical_state(120.0, 10.0, 80.0, false), "PLASTIC_GLOSS");
        assert_eq!(classify_optical_state(1_040_400.0, 8.0, 1800.0, true), "IN_BAND");
        assert_eq!(classify_optical_state(100.0, 100.0, 20.0, true), "TOO_BLURRY");
        assert_eq!(build_optical_band(&[-10.0, 20.0], 2.0), None);

        assert_eq!(decide_degloss_action("IN_BAND", 0), "PASS");
        assert_eq!(decide_degloss_action("PLASTIC_GLOSS", 0), "APPLY_DEGLOSS");
        assert_eq!(decide_degloss_action("PLASTIC_GLOSS", 2), "RERENDER");
        assert_eq!(decide_degloss_action("TOO_BLURRY", 0), "RERENDER");
    }
}

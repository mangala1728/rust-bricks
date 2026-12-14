//! ## Map
//! - Role: Stage 8 & §14 audio tuning DSP math (440Hz -> 432Hz cents/ratio), LUFS/peak QC, and ASR domain router.
//! - Inputs: Base/target Hz, cents shift, integrated LUFS, true peak dBFS, and ASR domain code (D1..D4).
//! - Outputs: Exact cents shift, pitch ratio, loudness QC verdict, and (engine, aligner, guard) route tuple.
//! - Invariants: Zero external dependencies; zero unwrap; nesting <= 2.

/// @outputs: 1
/// @domain: base_hz [20.0..20000.0]
/// @domain: target_hz [20.0..20000.0]
pub fn compute_tuning_cents(base_hz: f64, target_hz: f64) -> Option<f64> {
    if !base_hz.is_finite() || !target_hz.is_finite() {
        return None;
    }
    if !(20.0..=20000.0).contains(&base_hz) || !(20.0..=20000.0).contains(&target_hz) {
        return None;
    }
    let cents = 1200.0 * (target_hz / base_hz).log2();
    let scaled = cents * 1000.0;
    if !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1000.0)
}

/// @outputs: 1
/// @domain: cents [-1200.0..1200.0]
pub fn cents_to_pitch_ratio(cents: f64) -> Option<f64> {
    if !cents.is_finite() || !(-1200.0..=1200.0).contains(&cents) {
        return None;
    }
    let ratio = 2.0_f64.powf(cents / 1200.0);
    let scaled = ratio * 1_000_000.0;
    if !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1_000_000.0)
}

/// @outputs: 1
/// @domain: lufs [-70.0..0.0]
/// @domain: true_peak_db [-70.0..6.0]
pub fn check_audio_loudness(lufs: f64, true_peak_db: f64) -> &'static str {
    if !lufs.is_finite() || !true_peak_db.is_finite() {
        return "OUT_OF_RANGE";
    }
    if !(-70.0..=0.0).contains(&lufs) || !(-70.0..=6.0).contains(&true_peak_db) {
        return "OUT_OF_RANGE";
    }
    if true_peak_db > -0.5 {
        return "CLIPPING";
    }
    if !(-18.0..=-11.0).contains(&lufs) {
        return "OUT_OF_RANGE";
    }
    "PASS"
}

/// @outputs: 1
pub fn select_asr_route(domain: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match domain.trim() {
        "D1" => Some((
            "Breeze-ASR-25 / Qwen3-ASR-1.7B",
            "Qwen3-ForcedAligner-0.6B",
            "Silero VAD boundary tighten <= 0.1s; Taiwan Traditional Chinese + code-switch",
        )),
        "D2" => Some((
            "Qwen3-ASR-1.7B (post-BS-RoFormer)",
            "Qwen3-ForcedAligner-0.6B + FireRedASR2-AED",
            "Separate vocal stem first via BS-RoFormer/Mel-Band RoFormer before lyric check",
        )),
        "D3" => Some((
            "VibeVoice-ASR-HF (BF16 eager)",
            "Silero VAD",
            "Long-audio multi-speaker diarization + hotwords; must use attn_implementation=eager",
        )),
        "D4" => Some((
            "Cloud Hydrogen Oracle",
            "BS-RoFormer + VibeVoice-ASR-HF hotword prescreen",
            "Strict Sanskrit/Hindi keyword & sandhi red-line; fallback to cloud Hydrogen",
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_audio_tuning_and_asr_router() {
        assert_eq!(compute_tuning_cents(440.0, 432.0), Some(-31.767));
        assert_eq!(compute_tuning_cents(440.0, 5.0), None);
        assert_eq!(cents_to_pitch_ratio(-31.767), Some(0.981818));
        assert_eq!(cents_to_pitch_ratio(2000.0), None);
        assert_eq!(check_audio_loudness(-14.0, -0.9), "PASS");
        assert_eq!(check_audio_loudness(-14.0, 0.2), "CLIPPING");
        assert_eq!(check_audio_loudness(-25.0, -1.0), "OUT_OF_RANGE");
        assert!(select_asr_route("D1").is_some());
        assert!(select_asr_route("D4").is_some());
        assert!(select_asr_route("D9").is_none());
    }
}

//! ## Map
//! - Role: Video pipeline loader selection, engine frame constraints, and dataset policy gates.
//! - Inputs: Model filenames, engine names, frame counts, Sakugabooru tags/ratings, and fps strings.
//! - Outputs: Loader kind, frame validity, compliance booleans, canonical tags, and parsed fps.
//! - Invariants: Zero external dependencies, updated 8-category policy (LOW_GORE + Zero Animal Cruelty).

const BANNED_GORE_TAGS: [&str; 8] = [
    "guro",
    "gore",
    "decapitation",
    "dismemberment",
    "viscera",
    "body_horror",
    "genga",
    "sketch",
];

const BANNED_CRUELTY_TAGS: [&str; 5] = [
    "rodeo",
    "encierro",
    "bull_riding",
    "bullfight",
    "animal_cruelty",
];

/// @outputs: 1
pub fn detect_loader_kind(filename: &str) -> &'static str {
    if filename.trim().to_ascii_lowercase().ends_with(".gguf") {
        "gguf"
    } else {
        "safetensors"
    }
}

/// @outputs: 1
/// @domain: frames [1..3600]
pub fn is_valid_frame_count(engine: &str, frames: i64) -> bool {
    if !(1..=3600).contains(&frames) {
        return false;
    }
    match engine {
        "ltx25" => (frames - 1) % 8 == 0,
        "wan_animate2" => (frames - 1) % 4 == 0,
        "minimax_h3" => frames >= 5,
        _ => false,
    }
}

/// @outputs: 1
fn strip_zero_width(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' | '\u{00ad}'))
        .collect()
}

/// @outputs: 1
pub fn is_clip_policy_compliant(
    rating: &str,
    tags: &[&str],
    low_gore: bool,
    zero_animal_cruelty: bool,
) -> bool {
    if low_gore && !rating.eq_ignore_ascii_case("s") {
        return false;
    }
    for raw in tags {
        let low = strip_zero_width(raw).trim().to_ascii_lowercase();
        let gore_exempt = matches!(low.as_str(), "low_gore" | "no_gore");
        let gore_hit = low_gore
            && !gore_exempt
            && (low.contains("body_horror")
                || BANNED_GORE_TAGS
                    .iter()
                    .any(|b| low == *b || low.split(|c: char| !c.is_ascii_alphanumeric()).any(|part| part == *b)));
        if gore_hit {
            return false;
        }
        let collapsed: String = low.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if zero_animal_cruelty
            && (BANNED_CRUELTY_TAGS.iter().any(|b| low.contains(b))
                || collapsed.contains("bullfight")
                || collapsed.contains("bullriding")
                || collapsed.contains("animalcruelty"))
        {
            return false;
        }
    }
    true
}

/// @outputs: 1
pub fn resolve_sakuga_tag_alias(raw_tag: &str) -> &str {
    match raw_tag.trim() {
        "mushoku_tensei" => "mushoku_tensei_series",
        other => other,
    }
}

/// @outputs: 1
pub fn parse_ffprobe_fps_ratio(rate_str: &str) -> Option<f64> {
    let trimmed = rate_str.trim();
    if trimmed.is_empty() || trimmed == "0/0" {
        return None;
    }
    if let Some((num_s, den_s)) = trimmed.split_once('/') {
        let num: f64 = num_s.parse().ok()?;
        let den: f64 = den_s.parse().ok()?;
        if !num.is_finite() || !den.is_finite() || den <= 0.0 {
            return None;
        }
        let scaled = (num / den) * 1000.0;
        if !scaled.is_finite() {
            return None;
        }
        return Some(scaled.round() / 1000.0);
    }
    let val: f64 = trimmed.parse().ok()?;
    let scaled = val * 1000.0;
    if !val.is_finite() || val <= 0.0 || !scaled.is_finite() {
        return None;
    }
    Some(scaled.round() / 1000.0)
}

/// @outputs: 1
pub fn is_canonical_clip_id(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 6
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2] == b'_'
        && b[3].is_ascii_digit()
        && b[4].is_ascii_digit()
        && b[5].is_ascii_digit()
}

/// @outputs: 1
pub fn extract_clip_seq(stem: &str) -> Option<u32> {
    let prefix = stem.get(0..6)?;
    if !is_canonical_clip_id(prefix) {
        return None;
    }
    prefix[3..6].parse::<u32>().ok()
}

/// @outputs: 1
fn normalize_single_tag(raw: &str) -> String {
    let low = raw.trim().to_ascii_lowercase();
    let mut out = String::with_capacity(low.len());
    let mut prev_us = false;
    for ch in low.chars() {
        let keep = ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, ':' | '_' | '+' | '-');
        if keep {
            out.push(ch);
            prev_us = false;
        } else if !prev_us {
            out.push('_');
            prev_us = true;
        }
    }
    out.trim_matches('_').to_string()
}

/// @outputs: 1
/// @domain: width [1..16384]
/// @domain: height [1..16384]
pub fn normalize_clip_tags(
    raw_tags: &[String],
    category: &str,
    width: u32,
    height: u32,
) -> Option<Vec<String>> {
    if !(1..=16384).contains(&width) || !(1..=16384).contains(&height) {
        return None;
    }
    let cat_num = category.split('_').next().unwrap_or("00");
    let orient = if width > height {
        "landscape_16x9"
    } else if height > width {
        "portrait_9x16"
    } else {
        "square_1x1"
    };
    let max_dim = width.max(height);
    let min_dim = width.min(height);
    let res_tag = if min_dim >= 1080 || max_dim >= 1920 {
        "hd_1080p"
    } else if min_dim >= 720 || max_dim >= 1280 {
        "hd_720p"
    } else {
        "sd_480p"
    };
    let auto = [format!("cat_{cat_num}"), orient.to_string(), res_tag.to_string()];
    let mut cleaned = Vec::new();
    for t in raw_tags.iter().chain(auto.iter()) {
        let norm = normalize_single_tag(t);
        if !norm.is_empty() && !cleaned.contains(&norm) {
            cleaned.push(norm);
        }
    }
    Some(cleaned)
}

/// Resource budget contract for a compute action on a unified-memory AI host.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionResourceBudget {
    pub action: &'static str,
    pub min_free_ram_gib: f64,
    pub est_peak_ram_gib: f64,
    pub est_gpu_gtt_gib: f64,
    pub cpu_threads_ideal: u32,
    pub cpu_threads_throttled: u32,
    pub max_start_cpu_c: f64,
    pub max_start_gpu_busy_pct: f64,
    pub gpu_heavy: bool,
    pub needs_comfy_free_first: bool,
}

/// Point-in-time host telemetry snapshot for preflight gating.
#[derive(Debug, Clone, PartialEq)]
pub struct HostTelemetrySnapshot {
    pub mem_total_gib: f64,
    pub mem_avail_gib: f64,
    pub gtt_total_gib: f64,
    pub gtt_used_gib: f64,
    pub vram_used_gib: f64,
    pub gpu_busy_pct: f64,
    pub cpu_temp_c: f64,
    pub gpu_temp_c: f64,
    pub fan1_rpm: Option<u64>,
    pub load_1m: f64,
    pub bg_ci_cpu_pct: f64,
    pub bg_comfy_cpu_pct: f64,
    pub bg_llm_cpu_pct: f64,
}

/// Preflight gate verdict (`GO`, `THROTTLE`, or `DEFER`) with reasons.
#[derive(Debug, Clone, PartialEq)]
pub struct PreflightDecision {
    pub verdict: &'static str,
    pub recommended_cpu_threads: u32,
    pub should_free_comfy: bool,
    pub reasons: Vec<String>,
}

/// @outputs: 1
pub fn action_resource_budget(action: &str) -> Result<ActionResourceBudget, String> {
    let key = match action.trim() {
        "ltx25_q8_uncensored" => "ltx25_q8",
        "minimax_h3_fl2v_q8_uncensored" => "minimax_h3_fl2v_q8",
        "minimax_h3_ref2v_q8_uncensored" => "minimax_h3_ref2v_q8",
        "wan_animate2_distill_bf16" => "wan_animate2_bf16",
        other => other,
    };
    let b = match key {
        "sd_turbo_smoke" => ActionResourceBudget {
            action: "sd_turbo_smoke", min_free_ram_gib: 16.0, est_peak_ram_gib: 8.0,
            est_gpu_gtt_gib: 8.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 82.0, max_start_gpu_busy_pct: 70.0, gpu_heavy: false, needs_comfy_free_first: false,
        },
        "qwen_image_21" => ActionResourceBudget {
            action: "qwen_image_21", min_free_ram_gib: 48.0, est_peak_ram_gib: 34.0,
            est_gpu_gtt_gib: 34.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 78.0, max_start_gpu_busy_pct: 50.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "qwen_image_layered" => ActionResourceBudget {
            action: "qwen_image_layered", min_free_ram_gib: 56.0, est_peak_ram_gib: 42.0,
            est_gpu_gtt_gib: 42.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 76.0, max_start_gpu_busy_pct: 40.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "minimax_h3_ref2v_q8" => ActionResourceBudget {
            action: "minimax_h3_ref2v_q8", min_free_ram_gib: 64.0, est_peak_ram_gib: 46.0,
            est_gpu_gtt_gib: 46.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 76.0, max_start_gpu_busy_pct: 35.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "minimax_h3_fl2v_q8" => ActionResourceBudget {
            action: "minimax_h3_fl2v_q8", min_free_ram_gib: 64.0, est_peak_ram_gib: 48.0,
            est_gpu_gtt_gib: 48.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 76.0, max_start_gpu_busy_pct: 35.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "ltx25_q8" => ActionResourceBudget {
            action: "ltx25_q8", min_free_ram_gib: 72.0, est_peak_ram_gib: 54.0,
            est_gpu_gtt_gib: 54.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 75.0, max_start_gpu_busy_pct: 35.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "wan_animate2_bf16" => ActionResourceBudget {
            action: "wan_animate2_bf16", min_free_ram_gib: 76.0, est_peak_ram_gib: 58.0,
            est_gpu_gtt_gib: 58.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 75.0, max_start_gpu_busy_pct: 30.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "hunyuan_avatar_bf16" => ActionResourceBudget {
            action: "hunyuan_avatar_bf16", min_free_ram_gib: 84.0, est_peak_ram_gib: 62.0,
            est_gpu_gtt_gib: 56.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 72.0, max_start_gpu_busy_pct: 25.0, gpu_heavy: true, needs_comfy_free_first: true,
        },
        "ace_step_music" => ActionResourceBudget {
            action: "ace_step_music", min_free_ram_gib: 32.0, est_peak_ram_gib: 18.0,
            est_gpu_gtt_gib: 16.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 78.0, max_start_gpu_busy_pct: 50.0, gpu_heavy: true, needs_comfy_free_first: false,
        },
        "vlm_review_qwen4_35b" => ActionResourceBudget {
            action: "vlm_review_qwen4_35b", min_free_ram_gib: 72.0, est_peak_ram_gib: 53.0,
            est_gpu_gtt_gib: 53.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 76.0, max_start_gpu_busy_pct: 35.0, gpu_heavy: true, needs_comfy_free_first: true,
        },
        "vlm_review_nemochonk_95b" => ActionResourceBudget {
            action: "vlm_review_nemochonk_95b", min_free_ram_gib: 96.0, est_peak_ram_gib: 72.0,
            est_gpu_gtt_gib: 72.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 74.0, max_start_gpu_busy_pct: 30.0, gpu_heavy: true, needs_comfy_free_first: true,
        },
        "cpu_qc_or_build" => ActionResourceBudget {
            action: "cpu_qc_or_build", min_free_ram_gib: 12.0, est_peak_ram_gib: 4.0,
            est_gpu_gtt_gib: 0.0, cpu_threads_ideal: 8, cpu_threads_throttled: 4,
            max_start_cpu_c: 82.0, max_start_gpu_busy_pct: 100.0, gpu_heavy: false, needs_comfy_free_first: false,
        },
        _ => return Err(format!("UNKNOWN_ACTION: {action}")),
    };
    Ok(b)
}

/// @outputs: 1
fn check_snapshot_domains(s: &HostTelemetrySnapshot) -> Result<(), String> {
    let ok_mem = s.mem_total_gib.is_finite()
        && s.mem_avail_gib.is_finite()
        && (0.0..=1024.0).contains(&s.mem_avail_gib)
        && (0.0..=1024.0).contains(&s.mem_total_gib);
    let ok_gtt = s.gtt_total_gib.is_finite()
        && s.gtt_used_gib.is_finite()
        && s.vram_used_gib.is_finite()
        && (0.0..=1024.0).contains(&s.gtt_total_gib)
        && (0.0..=1024.0).contains(&s.gtt_used_gib)
        && (0.0..=1024.0).contains(&s.vram_used_gib);
    let ok_pct = s.gpu_busy_pct.is_finite() && (0.0..=100.0).contains(&s.gpu_busy_pct);
    let ok_thm = s.cpu_temp_c.is_finite()
        && s.gpu_temp_c.is_finite()
        && (0.0..=150.0).contains(&s.cpu_temp_c)
        && (0.0..=150.0).contains(&s.gpu_temp_c);
    let ok_load = s.load_1m.is_finite() && (0.0..=256.0).contains(&s.load_1m);
    let ok_bg = s.bg_ci_cpu_pct.is_finite()
        && s.bg_comfy_cpu_pct.is_finite()
        && s.bg_llm_cpu_pct.is_finite()
        && (0.0..=6400.0).contains(&s.bg_ci_cpu_pct)
        && (0.0..=6400.0).contains(&s.bg_comfy_cpu_pct)
        && (0.0..=6400.0).contains(&s.bg_llm_cpu_pct);
    if ok_mem && ok_gtt && ok_pct && ok_thm && ok_load && ok_bg {
        Ok(())
    } else {
        Err("SNAPSHOT_FIELD_OUT_OF_DOMAIN".to_string())
    }
}

/// @outputs: 1
pub fn evaluate_action_preflight(action: &str, snap: &HostTelemetrySnapshot) -> Result<PreflightDecision, String> {
    let b = action_resource_budget(action)?;
    check_snapshot_domains(snap)?;
    let mut defer_reasons: Vec<String> = Vec::new();
    let mut throttle_reasons: Vec<String> = Vec::new();
    let gtt_free = (snap.gtt_total_gib - snap.gtt_used_gib).max(0.0);
    if snap.mem_avail_gib < b.min_free_ram_gib {
        defer_reasons.push(format!("LOW_RAM: avail={:.1}GiB < min={:.1}GiB", snap.mem_avail_gib, b.min_free_ram_gib));
    }
    if snap.cpu_temp_c >= b.max_start_cpu_c + 6.0 {
        defer_reasons.push(format!("CPU_TOO_HOT: {:.1}C >= {:.1}C", snap.cpu_temp_c, b.max_start_cpu_c + 6.0));
    }
    if snap.gpu_temp_c >= 82.0 {
        defer_reasons.push(format!("GPU_TOO_HOT: {:.1}C >= 82.0C", snap.gpu_temp_c));
    }
    if b.gpu_heavy && snap.gpu_busy_pct > b.max_start_gpu_busy_pct {
        defer_reasons.push(format!("GPU_BUSY: {:.1}% > {:.1}%", snap.gpu_busy_pct, b.max_start_gpu_busy_pct));
    }
    if b.gpu_heavy && gtt_free < b.est_gpu_gtt_gib {
        defer_reasons.push(format!("LOW_GTT: free={:.1}GiB < need={:.1}GiB", gtt_free, b.est_gpu_gtt_gib));
    }
    if snap.cpu_temp_c >= b.max_start_cpu_c {
        throttle_reasons.push(format!("WARM_CPU: {:.1}C >= {:.1}C", snap.cpu_temp_c, b.max_start_cpu_c));
    }
    if snap.bg_ci_cpu_pct >= 40.0 {
        throttle_reasons.push(format!("LOCAL_CI_BUSY: {:.1}% >= 40.0%", snap.bg_ci_cpu_pct));
    }
    if snap.load_1m >= 6.0 {
        throttle_reasons.push(format!("HIGH_LOAD_1M: {:.2} >= 6.0", snap.load_1m));
    }
    if snap.mem_avail_gib < b.min_free_ram_gib + 20.0 {
        throttle_reasons.push(format!("TIGHT_RAM: avail={:.1}GiB < comfort={:.1}GiB", snap.mem_avail_gib, b.min_free_ram_gib + 20.0));
    }
    let should_free_comfy = b.needs_comfy_free_first && snap.gtt_used_gib >= 16.0;
    if !defer_reasons.is_empty() {
        defer_reasons.extend(throttle_reasons);
        return Ok(PreflightDecision { verdict: "DEFER", recommended_cpu_threads: b.cpu_threads_throttled, should_free_comfy, reasons: defer_reasons });
    }
    if !throttle_reasons.is_empty() {
        return Ok(PreflightDecision { verdict: "THROTTLE", recommended_cpu_threads: b.cpu_threads_throttled, should_free_comfy, reasons: throttle_reasons });
    }
    Ok(PreflightDecision { verdict: "GO", recommended_cpu_threads: b.cpu_threads_ideal, should_free_comfy, reasons: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_pipeline_and_policy_bricks() {
        assert_eq!(detect_loader_kind("ltx-2.5-Q8_0.gguf"), "gguf");
        assert_eq!(detect_loader_kind("wan_animate_2.safetensors"), "safetensors");
        assert!(is_valid_frame_count("ltx25", 73));
        assert!(!is_valid_frame_count("ltx25", 74));
        assert!(is_valid_frame_count("wan_animate2", 73));
        assert!(!is_valid_frame_count("minimax_h3", 4));

        assert!(is_clip_policy_compliant("s", &["fighting", "blood", "toguro", "low_gore"], true, true));
        assert!(!is_clip_policy_compliant("s", &["decapitation"], true, true));
        assert!(!is_clip_policy_compliant("s", &["extreme_gore"], true, true));
        assert!(!is_clip_policy_compliant("s", &["extreme-gore"], true, true));
        assert!(!is_clip_policy_compliant("s", &["mild_body_horror"], true, true));
        assert!(!is_clip_policy_compliant("s", &["rough_sketch"], true, true));
        assert!(!is_clip_policy_compliant("s", &["rodeo"], true, true));
        assert!(!is_clip_policy_compliant("s", &["bull\u{200b}fight"], true, true));
        assert!(!is_clip_policy_compliant("s", &["bull\u{2060}fight"], true, true));
        assert!(!is_clip_policy_compliant("s", &["animal-cruelty"], true, true));
        assert!(!is_clip_policy_compliant("q", &["fighting"], true, true));

        assert_eq!(resolve_sakuga_tag_alias("mushoku_tensei"), "mushoku_tensei_series");
        assert_eq!(parse_ffprobe_fps_ratio("24000/1001"), Some(23.976));
        assert_eq!(parse_ffprobe_fps_ratio("1e308/1"), None);
        assert_eq!(parse_ffprobe_fps_ratio("0/0"), None);

        assert!(is_canonical_clip_id("01_026"));
        assert!(!is_canonical_clip_id("01_26"));
        assert_eq!(extract_clip_seq("07_006_pool"), Some(6));
        assert_eq!(extract_clip_seq("pool_006"), None);

        let tags = normalize_clip_tags(
            &["Fighting!!".into(), "mushoku_tensei_iii:_isekai".into(), "fighting".into()],
            "01_anime_combat_magic",
            854,
            480,
        );
        assert_eq!(
            tags,
            Some(vec![
                "fighting".to_string(),
                "mushoku_tensei_iii:_isekai".to_string(),
                "cat_01".to_string(),
                "landscape_16x9".to_string(),
                "sd_480p".to_string(),
            ])
        );
        assert!(normalize_clip_tags(&[], "01_anime_combat_magic", 0, 480).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_action_preflight_go_throttle_defer() {
        let base = HostTelemetrySnapshot {
            mem_total_gib: 184.0, mem_avail_gib: 150.0, gtt_total_gib: 160.0,
            gtt_used_gib: 12.0, vram_used_gib: 4.0, gpu_busy_pct: 5.0,
            cpu_temp_c: 55.0, gpu_temp_c: 35.0, fan1_rpm: Some(1500),
            load_1m: 1.2, bg_ci_cpu_pct: 5.0, bg_comfy_cpu_pct: 2.0, bg_llm_cpu_pct: 1.0,
        };
        let go = evaluate_action_preflight("minimax_h3_ref2v_q8_uncensored", &base).expect("go");
        assert_eq!(go.verdict, "GO");
        assert_eq!(go.recommended_cpu_threads, 8);
        assert!(!go.should_free_comfy);

        let mut ci_busy = base.clone();
        ci_busy.bg_ci_cpu_pct = 75.0;
        let th = evaluate_action_preflight("hunyuan_avatar_bf16", &ci_busy).expect("throttle");
        assert_eq!(th.verdict, "THROTTLE");
        assert_eq!(th.recommended_cpu_threads, 4);

        let mut hot = base.clone();
        hot.cpu_temp_c = 80.5;
        hot.gtt_used_gib = 20.0;
        let df = evaluate_action_preflight("hunyuan_avatar_bf16", &hot).expect("defer hot");
        assert_eq!(df.verdict, "DEFER");
        assert!(df.should_free_comfy);

        let mut low_ram = base.clone();
        low_ram.mem_avail_gib = 40.0;
        assert_eq!(evaluate_action_preflight("ltx25_q8", &low_ram).expect("defer ram").verdict, "DEFER");

        let mut busy_gpu = base.clone();
        busy_gpu.gpu_busy_pct = 60.0;
        assert_eq!(evaluate_action_preflight("wan_animate2_bf16", &busy_gpu).expect("defer gpu").verdict, "DEFER");

        assert!(evaluate_action_preflight("nonexistent_engine", &base).is_err());
        let mut bad = base;
        bad.gpu_busy_pct = 150.0;
        assert!(evaluate_action_preflight("ltx25_q8", &bad).is_err());
    }
}

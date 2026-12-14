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
}

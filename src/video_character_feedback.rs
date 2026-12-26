//! ## Map
//! - Role: Pure 09-contract algorithms for Character Positive/Negative Bible & Repeat-Feedback Auto-Distiller.
//! - Inputs: Raw pattern keys, repeat counts, feedback notes, base prompts, and character anchors/guards.
//! - Outputs: Normalized keys, escalation tiers, auto-classified categories, merged prompts, and few-shot guidance.
//! - Invariants: Zero external dependencies; zero unwrap; zero recursion; nesting <= 2; bounded loops.

const MAX_BIBLE_TERMS: usize = 32;

/// @outputs: 1
pub fn normalize_pattern_key(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains("..") || trimmed.contains('/') || trimmed.contains('\\') {
        return Err("Invalid pattern_key: empty or contains unsafe path chars".to_string());
    }
    let mut out = String::new();
    let mut prev_us = false;
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_us = false;
        } else if (ch == '_' || ch == '-' || ch == ' ') && !prev_us && !out.is_empty() {
            out.push('_');
            prev_us = true;
        } else if !ch.is_ascii() || (!matches!(ch, '_' | '-' | ' ') && !ch.is_ascii_alphanumeric()) {
            return Err(format!("Invalid char in pattern_key: {ch}"));
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.len() < 2 || out.len() > 64 {
        return Err("pattern_key must normalize to 2..=64 ASCII chars".to_string());
    }
    Ok(out)
}

/// @outputs: 1
/// @domain: repeat_count [0..100000]
/// @domain: char_negative_count [0..100000]
/// @domain: lora_pos_count [0..100000]
pub fn classify_feedback_promotion(
    repeat_count: usize,
    char_negative_count: usize,
    lora_pos_count: usize,
) -> Result<(&'static str, &'static str), String> {
    if repeat_count > 100_000 || char_negative_count > 100_000 || lora_pos_count > 100_000 {
        return Err("Feedback counts out of domain [0..100000]".to_string());
    }
    let promo = if repeat_count >= 3 {
        "PROPOSE_HOOK_OR_SKILL"
    } else if repeat_count == 2 {
        "PROMOTE_DICT_OR_BIBLE"
    } else {
        "RECORD_ONLY"
    };
    let lora_tier = if char_negative_count >= 3 && lora_pos_count >= 15 {
        "LORA_READY_TO_TRAIN"
    } else if char_negative_count >= 3 {
        "COLLECT_LORA_BUCKET"
    } else {
        "PROMPT_AND_REF_LAYER"
    };
    Ok((promo, lora_tier))
}

/// @outputs: 1
pub fn auto_classify_note_category(note: &str) -> &'static str {
    let low = note.to_ascii_lowercase();
    if low.contains("face") || low.contains("hair") || low.contains("outfit") || low.contains("eye")
        || note.contains("臉") || note.contains("髮") || note.contains("衣") || note.contains("特徵") || note.contains("造型")
    {
        return "character_trait";
    }
    if low.contains("pose") || low.contains("head") || low.contains("hand") || low.contains("fall")
        || note.contains("姿勢") || note.contains("頭朝下") || note.contains("動作") || note.contains("手")
    {
        return "motion_pose";
    }
    if low.contains("gloss") || low.contains("sub") || low.contains("432") || low.contains("blur")
        || note.contains("油光") || note.contains("字幕") || note.contains("清晰")
    {
        return "optical_or_sub";
    }
    if low.contains("camera") || low.contains("orbit") || low.contains("dolly") || low.contains("pan")
        || note.contains("鏡頭") || note.contains("機位") || note.contains("構圖")
    {
        return "camera_framing";
    }
    "general_style"
}

/// @outputs: 1
fn append_unique_terms(base: &str, extras: &[String]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for seg in base.split(',') {
        let t = seg.trim();
        if !t.is_empty() {
            parts.push(t.to_string());
        }
    }
    let mut added = 0_usize;
    for raw in extras {
        if added >= MAX_BIBLE_TERMS {
            break;
        }
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        let low = t.to_ascii_lowercase();
        let dup = parts.iter().any(|p| p.to_ascii_lowercase() == low);
        if !dup {
            parts.push(t.to_string());
            added += 1;
        }
    }
    parts.join(", ")
}

/// @outputs: 2
pub fn merge_prompt_with_bible(
    base_prompt: &str,
    base_negative: &str,
    pos_anchors: &[String],
    neg_guards: &[String],
) -> (String, String) {
    let pos = append_unique_terms(base_prompt, pos_anchors);
    let neg = append_unique_terms(base_negative, neg_guards);
    (pos, neg)
}

/// @outputs: 1
pub fn build_character_fewshot_guidance(
    character_id: &str,
    pos_anchors: &[String],
    neg_guards: &[String],
    neg_reasons: &[String],
    has_pos_img: bool,
    has_neg_img: bool,
) -> String {
    let mut lines = vec![format!("Character Bible for '{character_id}':")];
    if !pos_anchors.is_empty() {
        let take_pos: Vec<String> = pos_anchors.iter().take(16).cloned().collect();
        lines.push(format!("- MUST preserve positive traits: {}", take_pos.join(", ")));
    }
    if !neg_guards.is_empty() {
        let take_neg: Vec<String> = neg_guards.iter().take(16).cloned().collect();
        lines.push(format!("- MUST reject negative defects: {}", take_neg.join(", ")));
    }
    if !neg_reasons.is_empty() {
        let take_rsn: Vec<String> = neg_reasons.iter().take(8).cloned().collect();
        lines.push(format!("- Known past failure reasons: {}", take_rsn.join(" | ")));
    }
    if has_pos_img || has_neg_img {
        lines.push(format!(
            "- Reference frames prepended: positive_ref={has_pos_img}, negative_ref={has_neg_img}. Compare video frames against them strictly."
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_normalize_and_classify_bounds() {
        assert_eq!(normalize_pattern_key("Voice Pin - S02!").ok(), None);
        assert_eq!(normalize_pattern_key("voice_pin-s02 "), Ok("voice_pin_s02".to_string()));
        assert!(normalize_pattern_key("../evil").is_err());
        assert!(normalize_pattern_key("a").is_err());
        assert_eq!(classify_feedback_promotion(1, 0, 0), Ok(("RECORD_ONLY", "PROMPT_AND_REF_LAYER")));
        assert_eq!(classify_feedback_promotion(2, 2, 10), Ok(("PROMOTE_DICT_OR_BIBLE", "PROMPT_AND_REF_LAYER")));
        assert_eq!(classify_feedback_promotion(3, 3, 14), Ok(("PROPOSE_HOOK_OR_SKILL", "COLLECT_LORA_BUCKET")));
        assert_eq!(classify_feedback_promotion(4, 3, 15), Ok(("PROPOSE_HOOK_OR_SKILL", "LORA_READY_TO_TRAIN")));
        assert!(classify_feedback_promotion(100_001, 0, 0).is_err());
    }

    /// @outputs: 1
    #[test]
    fn test_merge_prompt_and_fewshot() {
        let (p, n) = merge_prompt_with_bible(
            "2D cartoon bird, forest",
            "blur, text",
            &["Emerald Green Parrot".to_string(), "forest".to_string()],
            &["plastic skin".to_string(), "TEXT".to_string()],
        );
        assert_eq!(p, "2D cartoon bird, forest, Emerald Green Parrot");
        assert_eq!(n, "blur, text, plastic skin");
        let g = build_character_fewshot_guidance(
            "char_aruna",
            &["emerald feathers".to_string()],
            &["mutated beak".to_string()],
            &["beak turned grey".to_string()],
            true,
            false,
        );
        assert!(g.contains("char_aruna"));
        assert!(g.contains("positive_ref=true"));
    }
}

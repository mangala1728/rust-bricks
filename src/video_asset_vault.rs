//! ## Map
//! - Role: Pure 09-contract Stage 7 Asset Vault & Stage 2 P0 Director helpers.
//! - Inputs: Entity keys, raw prose strings, beat indices, and beat limits.
//! - Outputs: Validated entity keys, bounded beat slices, and camera/duration suggestions.
//! - Invariants: Zero unsafe, zero global mutables, zero unwrap, zero recursion, nesting <= 2.

/// @outputs: 1
pub fn is_valid_entity_key(key: &str) -> bool {
    if key.len() < 6 || key.len() > 64 {
        return false;
    }
    let Some(prefix) = ["char_", "style_", "world_", "prop_", "act_"]
        .iter()
        .find(|p| key.starts_with(**p))
    else {
        return false;
    };
    let suffix = &key[prefix.len()..];
    !suffix.is_empty()
        && suffix.bytes().any(|b| b.is_ascii_alphanumeric())
        && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// @outputs: 1
/// @domain: max_beats [1..32]
pub fn split_prose_into_beats(prose: &str, max_beats: usize) -> Result<Vec<String>, String> {
    if !(1..=32).contains(&max_beats) {
        return Err(format!("max_beats out of domain [1..32]: {max_beats}"));
    }
    if prose.trim().is_empty() {
        return Err("prose must not be empty".to_string());
    }
    let mut beats = Vec::new();
    for seg in prose.split(['\n', '。', '.', '！', '!', '？', '?']) {
        let trimmed = seg.trim();
        if trimmed.is_empty() {
            continue;
        }
        beats.push(trimmed.to_string());
        if beats.len() >= max_beats {
            break;
        }
    }
    if beats.is_empty() {
        return Err("no valid beats extracted from prose".to_string());
    }
    Ok(beats)
}

/// @outputs: 2
/// @domain: beat_index [0..31]
/// @domain: total_beats [1..32]
pub fn suggest_camera_for_beat(
    beat_index: usize,
    total_beats: usize,
    beat_text: &str,
) -> Result<(&'static str, f64), String> {
    if beat_index > 31 {
        return Err(format!("beat_index out of domain [0..31]: {beat_index}"));
    }
    if !(1..=32).contains(&total_beats) || beat_index >= total_beats {
        return Err(format!("beat_index ({beat_index}) / total_beats ({total_beats}) out of domain"));
    }
    let low = beat_text.to_ascii_lowercase();
    let en_action = ["punch", "punches", "dash", "dashes", "jump", "jumps", "leap", "leaps", "spin", "spins", "slash", "slashes", "kick", "kicks", "strike", "strikes"];
    let zh_action = ["衝", "躍", "拳", "揮", "轉"];
    let has_en = low.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| en_action.contains(&w));
    let is_action = has_en || zh_action.iter().any(|kw| beat_text.contains(kw));
    if is_action {
        return Ok(("low_angle_whip_pan", 3.0));
    }
    if beat_index == 0 {
        return Ok(("wide_establishing", 3.5));
    }
    if beat_index + 1 == total_beats {
        return Ok(("close_up_hold", 3.0));
    }
    Ok(("medium_tracking", 2.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_entity_key_and_beats() {
        assert!(is_valid_entity_key("char_krishna_01"));
        assert!(is_valid_entity_key("style_shonen_sakuga"));
        assert!(!is_valid_entity_key("char_Bad"));
        assert!(!is_valid_entity_key("../evil"));
        assert!(!is_valid_entity_key("char_"));
        assert!(!is_valid_entity_key("style_"));
        assert!(!is_valid_entity_key("char__"));
        let beats = split_prose_into_beats("Hero enters courtyard. Hero leaps over wall!", 8);
        assert_eq!(beats.as_ref().map(Vec::len), Ok(2));
        assert!(split_prose_into_beats("   ", 4).is_err());
        assert!(split_prose_into_beats("Hero walks.", 0).is_err());
        assert_eq!(suggest_camera_for_beat(0, 2, "Hero stands"), Ok(("wide_establishing", 3.5)));
        assert_eq!(suggest_camera_for_beat(1, 2, "Hero leaps"), Ok(("low_angle_whip_pan", 3.0)));
        assert_eq!(suggest_camera_for_beat(0, 1, "Hero eats spinach"), Ok(("wide_establishing", 3.5)));
        assert!(suggest_camera_for_beat(2, 1, "Hero stands").is_err());
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/ctx_knowledge_core — Pure Knowledge-Budget Token Estimation, Summary Compression, Slug & YMD Date Math
// - Inputs: UTF-8 text, summary strings, slug strings, YYYY-MM-DD date strings
// - Outputs: Exact `ctx.py` / `ctx-dossier.py` token counts, bounded summaries, slug/date verdicts
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

/// Returns true if `ch` is in the CJK token ranges (`U+4E00..=9FFF`, `3000..=303F`, `FF00..=FFEF`).
/// @outputs: 2
pub fn ctx_is_cjk(ch: char) -> bool {
    let o = ch as u32;
    (0x4E00..=0x9FFF).contains(&o)
        || (0x3000..=0x303F).contains(&o)
        || (0xFF00..=0xFFEF).contains(&o)
}

/// Estimates token count matching `ctx.py::estimate_tokens`: `cjk + ceil(other / 4)`.
/// @outputs: 1
pub fn ctx_estimate_tokens(text: &str) -> u64 {
    let mut cjk = 0u64;
    let mut other = 0u64;
    for ch in text.chars() {
        if ctx_is_cjk(ch) {
            cjk += 1;
        } else {
            other += 1;
        }
    }
    cjk + other.div_ceil(4)
}

/// Compresses `summary` to fit within `max_tokens` (`1..=100000`), truncating at char boundary with `...`.
/// @outputs: 2
/// @domain: max_tokens [1..100000]
pub fn ctx_compress_summary(summary: &str, max_tokens: u64) -> Option<String> {
    if max_tokens < 1 || max_tokens > 100_000 {
        return None;
    }
    let clean = summary.split_whitespace().collect::<Vec<_>>().join(" ");
    if ctx_estimate_tokens(&clean) <= max_tokens {
        return Some(clean);
    }
    let mut out = String::new();
    for ch in clean.chars() {
        out.push(ch);
        if ctx_estimate_tokens(&out) + 1 >= max_tokens {
            out.pop();
            break;
        }
    }
    out.push_str("...");
    Some(out)
}

/// Validates lowercase ASCII `slug` (`[a-z0-9-]`, non-empty, no leading/trailing/double `-`).
/// @outputs: 2
pub fn ctx_is_valid_slug(slug: &str) -> bool {
    if slug.is_empty() || slug.len() > 64 || slug.starts_with('-') || slug.ends_with('-') || slug.contains("--") {
        return false;
    }
    slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Parses `YYYY-MM-DD` into days since Unix epoch (`1970-01-01`), rejecting invalid calendar dates.
/// @outputs: 2
pub fn ctx_parse_ymd_days(s: &str) -> Option<i32> {
    let t = s.trim();
    let b = t.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    if !b[0..4].iter().all(|c| c.is_ascii_digit())
        || !b[5..7].iter().all(|c| c.is_ascii_digit())
        || !b[8..10].iter().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let y: i32 = t[0..4].parse().ok()?;
    let m: u32 = t[5..7].parse().ok()?;
    let d: u32 = t[8..10].parse().ok()?;
    if !(1900..=2200).contains(&y) || !(1..=12).contains(&m) || d < 1 {
        return None;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    let max_d = match m {
        2 => if leap { 29 } else { 28 },
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if d > max_d {
        return None;
    }
    let yr = if m <= 2 { y - 1 } else { y };
    let era = yr.div_euclid(400);
    let yoe = yr.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 } as i32;
    let doy = (153 * mp + 2) / 5 + (d as i32) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_ctx_token_estimation_and_compression() {
        assert_eq!(ctx_estimate_tokens("測試abcd"), 3);
        assert_eq!(ctx_estimate_tokens("abcde"), 2);
        let long = "這是一段很長的中文摘要用來測試壓縮上限".repeat(4);
        let c = ctx_compress_summary(&long, 12).expect("valid");
        assert!(c.ends_with("...") && ctx_estimate_tokens(&c) <= 13);
        assert!(ctx_compress_summary("x", 0).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_ctx_slug_validation() {
        assert!(ctx_is_valid_slug("rust-bricks-v2"));
        assert!(!ctx_is_valid_slug("-bad"));
        assert!(!ctx_is_valid_slug("BadSlug"));
        assert!(!ctx_is_valid_slug("a--b"));
    }

    /// @outputs: 1
    #[test]
    fn test_ctx_ymd_days_epoch_and_leap() {
        assert_eq!(ctx_parse_ymd_days("1970-01-01"), Some(0));
        assert_eq!(ctx_parse_ymd_days("2024-02-29"), Some(19782));
        assert_eq!(ctx_parse_ymd_days("2023-02-29"), None);
        assert_eq!(ctx_parse_ymd_days("2026-13-01"), None);
        assert_eq!(ctx_parse_ymd_days("2026-+1-+1"), None);
    }
}

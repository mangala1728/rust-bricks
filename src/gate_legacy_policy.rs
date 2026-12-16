// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/gate_legacy_policy — Pure Policy Bricks for Exam-Leak, Semver, AI-Author Fallback, Decisions-Targets, and R13-9 Safety Checks
// - Inputs: Rule lines, version strings, git author strings, DECISIONS target text, R13-9 YAML fields
// - Outputs: Deterministic Option/Vec verdicts (`0` deps, zero recursion, nesting <= 2, <= 60 lines/fn)
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), R09-4 @domain guards.

/// Detects exam-history leakage in `.rules.md` (`補考` or `第[Chinese/ASCII digits]輪`).
/// @outputs: 2
pub fn gate_detect_exam_leak_line(line: &str) -> Option<&'static str> {
    if line.contains("補考") {
        return Some("補考");
    }
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] != '第' { i += 1; continue; }
        let mut j = i + 1;
        while j < chars.len() && "一二三四五六七八九十〇0123456789".contains(chars[j]) {
            j += 1;
        }
        if j > i + 1 && j < chars.len() && chars[j] == '輪' {
            return Some("第N輪");
        }
        i += 1;
    }
    None
}

/// Returns true if `v` is empty or `<placeholder>`.
/// @outputs: 2
pub fn gate_is_placeholder_val(v: &str) -> bool {
    let t = v.trim();
    t.is_empty() || (t.starts_with('<') && t.ends_with('>'))
}

/// Returns true if bytes immediately before `pos` (ignoring spaces) end with `>` or `>=`.
/// @outputs: 2
/// @domain: pos [0..1000000]
fn has_cmp_prefix(bytes: &[u8], pos: usize) -> bool {
    if pos > 1_000_000 || pos > bytes.len() {
        return false;
    }
    let mut p = pos;
    while p > 0 && bytes[p - 1].is_ascii_whitespace() {
        p -= 1;
    }
    p > 0 && (bytes[p - 1] == b'>' || (p >= 2 && bytes[p - 2] == b'>' && bytes[p - 1] == b'='))
}

/// Parses a dotted integer triple starting at `s[start..]`.
/// @outputs: 2
/// @domain: start [0..1000000]
fn parse_triple_at(s: &str, start: usize) -> (Option<(u32, u32, u32)>, usize) {
    if start > 1_000_000 || start > s.len() {
        return (None, s.len());
    }
    let bytes = s.as_bytes();
    let mut nums: Vec<u32> = Vec::new();
    let mut k = start;
    while k < bytes.len() && nums.len() < 3 {
        let st = k;
        while k < bytes.len() && bytes[k].is_ascii_digit() { k += 1; }
        if k == st { break; }
        let Ok(v) = s[st..k].parse::<u32>() else { return (None, k.max(start + 1)); };
        nums.push(v);
        if k < bytes.len() && bytes[k] == b'.' { k += 1; } else { break; }
    }
    if nums.len() >= 2 || (nums.len() == 1 && has_cmp_prefix(bytes, start)) {
        (Some((nums[0], *nums.get(1).unwrap_or(&0), *nums.get(2).unwrap_or(&0))), k)
    } else {
        (None, k)
    }
}

/// Extracts the first `major.minor[.patch]` semantic version triple from `s` (supports `>=N`).
/// @outputs: 2
pub fn gate_parse_semver_triple(s: &str) -> Option<(u32, u32, u32)> {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() || (i > 0 && bytes[i - 1] == b'.') {
            i += 1;
            continue;
        }
        let (res, k) = parse_triple_at(s, i);
        if res.is_some() { return res; }
        i = k.max(i + 1);
    }
    None
}

/// Compares `got >= want` across two `(major, minor, patch)` triples.
/// @outputs: 2
/// @domain: got_maj [0..1000000]
/// @domain: got_min [0..1000000]
/// @domain: got_pat [0..1000000]
/// @domain: want_maj [0..1000000]
/// @domain: want_min [0..1000000]
/// @domain: want_pat [0..1000000]
pub fn gate_compare_semver_ge(
    got_maj: u32, got_min: u32, got_pat: u32,
    want_maj: u32, want_min: u32, want_pat: u32,
) -> Option<bool> {
    if got_maj > 1_000_000 || got_min > 1_000_000 || got_pat > 1_000_000
        || want_maj > 1_000_000 || want_min > 1_000_000 || want_pat > 1_000_000
    {
        return None;
    }
    Some((got_maj, got_min, got_pat) >= (want_maj, want_min, want_pat))
}

/// Checks if an author string matches AI/bot word tokens (splits camelCase; `"Lucia"` != `"ci"`).
/// @outputs: 3
pub fn gate_is_ai_author_fallback(author: &str) -> Option<bool> {
    if author.trim().is_empty() {
        return None;
    }
    let mut spaced = String::with_capacity(author.len() + 8);
    let mut prev_low = false;
    for ch in author.chars() {
        if prev_low && ch.is_ascii_uppercase() {
            spaced.push(' ');
        }
        spaced.push(ch.to_ascii_lowercase());
        prev_low = ch.is_ascii_lowercase() || ch.is_ascii_digit();
    }
    let ai_words = [
        "claude", "anthropic", "copilot", "gpt", "openai", "codex", "gemini",
        "bot", "bots", "agent", "cursor", "devin", "aider", "automation", "ci",
        "dependabot", "renovate", "actions",
    ];
    let hit = spaced.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| !t.is_empty() && ai_words.contains(&t));
    Some(hit)
}

/// Extracts `(D-NNNN, note)` targets outside `（`/`(` parentheses from a DECISIONS declaration line.
/// @outputs: 1
pub fn gate_parse_decisions_targets(rest: &str) -> Vec<(String, String)> {
    let chars: Vec<(usize, char)> = rest.char_indices().collect();
    let mut depth = 0usize;
    let mut hits: Vec<usize> = Vec::new();
    let mut idx = 0usize;
    while idx < chars.len() {
        let (byte_i, ch) = chars[idx];
        if ch == '（' || ch == '(' { depth += 1; idx += 1; continue; }
        if ch == '）' || ch == ')' { depth = depth.saturating_sub(1); idx += 1; continue; }
        let slice = &rest[byte_i..];
        let is_d = depth == 0 && slice.starts_with("D-") && slice.len() >= 6 && slice.as_bytes()[2..6].iter().all(|b| b.is_ascii_digit());
        if is_d { hits.push(byte_i); }
        idx += 1;
    }
    let mut out = Vec::new();
    for (n, &start) in hits.iter().enumerate() {
        let end = if n + 1 < hits.len() { hits[n + 1] } else { rest.len() };
        let mut note = rest[start + 6..end].trim_matches(|c: char| c.is_whitespace() || "、，,;；。".contains(c)).to_string();
        if note.starts_with('（') && note.ends_with('）') && note.len() >= 6 {
            note = note[3..note.len() - 3].to_string();
        }
        out.push((rest[start..start + 6].to_string(), note));
    }
    out
}

/// Validates R13-9 safety-classification fields with asymmetric `"否"` (>=80 chars) vs `"是"` rules.
/// @outputs: 1
pub fn gate_validate_safety_fields(
    proj: &str, date: &str, reviewer: &str, usage: &str, ack: &str,
    critical: &str, reason: &str, impact: &str, ruleset: &str,
) -> Vec<&'static str> {
    let mut errs = Vec::new();
    if gate_is_placeholder_val(proj) { errs.push("專案未填"); }
    if gate_is_placeholder_val(date) { errs.push("判定日期未填"); }
    if gate_is_placeholder_val(reviewer) { errs.push("確認人未填"); }
    if gate_is_placeholder_val(usage) || usage.chars().count() < 20 { errs.push("最終用途描述不足20字"); }
    if ack.trim() != "是" { errs.push("後果已告知並確認須為是"); }
    if critical.trim() != "是" && critical.trim() != "否" {
        errs.push("安全關鍵須為是或否");
        return errs;
    }
    let expected = if critical.trim() == "否" { "一般" } else { "ISO26262" };
    if critical.trim() == "否" && (gate_is_placeholder_val(reason) || reason.chars().count() < 80) {
        errs.push("不涉及理由不足80字");
    }
    if critical.trim() == "是" && gate_is_placeholder_val(impact) {
        errs.push("影響路徑未填");
    }
    if ruleset.trim() != expected { errs.push("適用規則集不符"); }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_exam_leak_and_semver() {
        assert_eq!(gate_detect_exam_leak_line("第八輪：注意"), Some("第N輪"));
        assert_eq!(gate_detect_exam_leak_line("補考紀錄"), Some("補考"));
        assert_eq!(gate_detect_exam_leak_line("正常條文 R09-1"), None);
        assert_eq!(gate_parse_semver_triple("Python 3.15.2"), Some((3, 15, 2)));
        assert_eq!(gate_parse_semver_triple("v22.1.0"), Some((22, 1, 0)));
        assert_eq!(gate_parse_semver_triple(">=99"), Some((99, 0, 0)));
        assert_eq!(gate_parse_semver_triple("4294967296.0.0"), None);
        assert_eq!(gate_compare_semver_ge(3, 15, 2, 3, 12, 0), Some(true));
        assert_eq!(gate_compare_semver_ge(3, 11, 0, 3, 12, 0), Some(false));
    }

    /// @outputs: 1
    #[test]
    fn test_ai_author_camel_and_lucia() {
        assert_eq!(gate_is_ai_author_fallback(""), None);
        assert_eq!(gate_is_ai_author_fallback("Lucia <lucia@example.com>"), Some(false));
        assert_eq!(gate_is_ai_author_fallback("CodexBot <bot@ex.com>"), Some(true));
        assert_eq!(gate_is_ai_author_fallback("Antigravity Agent <a@local>"), Some(true));
    }

    /// @outputs: 1
    #[test]
    fn test_decisions_targets_and_safety_asymmetry() {
        let t = gate_parse_decisions_targets("D-0054（依 D-0050 查證）");
        assert_eq!(t, vec![("D-0054".to_string(), "依 D-0050 查證".to_string())]);
        let ok = gate_validate_safety_fields("p", "2026-12-16", "mangala", &"用".repeat(20), "是", "是", "", "controller", "ISO26262");
        assert!(ok.is_empty());
        let bad_no = gate_validate_safety_fields("p", "2026-12-16", "mangala", &"用".repeat(20), "是", "否", "太短", "", "一般");
        assert!(bad_no.contains(&"不涉及理由不足80字"));
    }
}

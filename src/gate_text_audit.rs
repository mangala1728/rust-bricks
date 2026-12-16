// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/gate_text_audit — Pure Text Normalization, Bold-Phrase Drift Extraction, Case-Gate Guards, & Wilson-95% Math
// - Inputs: Markdown rule/codex text, case-gate command/history lines, model-license `(k, n)` counts
// - Outputs: Normalized strings, bold phrases, danger/append-only verdicts, Wilson 95% intervals
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

/// Normalizes rule/codex text by stripping whitespace and punctuation (`rules-drift-check.py` parity).
/// @outputs: 1
pub fn gate_norm_rule_text(s: &str) -> String {
    let punct = "「」『』（）()：:，,。.、；;—–-*`";
    s.chars()
        .filter(|c| !c.is_whitespace() && !punct.contains(*c))
        .collect()
}

/// Checks if a bold phrase should be skipped (`SKIP` metadata or rule/ID prefix or `< 3` norm chars).
/// @outputs: 2
fn should_skip_bold_phrase(ph: &str) -> bool {
    let skip = ["強制·已檢", "建議·待檢", "制度·可稽核", "制度", "核心", "本檔是條文的權威版。", "以本檔為準，並同步法典"];
    if skip.contains(&ph) || gate_norm_rule_text(ph).chars().count() < 3 {
        return true;
    }
    let t_num = ph.starts_with('T') && ph.as_bytes().get(1).map(|b| b.is_ascii_digit()).unwrap_or(false);
    ph.starts_with("R0") || ph.starts_with("R1") || t_num
        || ph.starts_with("D-") || ph.starts_with("W-") || ph.starts_with("BR-")
}

/// Extracts bold phrases (`**...**`, 2..=80 chars) from a single line.
/// @outputs: 1
fn extract_bold_phrases_in_line(line: &str, out: &mut Vec<String>) {
    let mut rest = line;
    while let Some(s) = rest.find("**") {
        let after = &rest[s + 2..];
        let Some(e) = after.find("**") else { break; };
        let inner = after[..e].trim();
        let char_len = inner.chars().count();
        if (2..=80).contains(&char_len) && !should_skip_bold_phrase(inner) {
            out.push(inner.to_string());
        }
        rest = &after[e + 2..];
    }
}

/// Extracts single-line `**...**` (2..=80 chars) bold phrases from Markdown text.
/// @outputs: 1
pub fn gate_extract_bold_phrases(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        extract_bold_phrases_in_line(line, &mut out);
    }
    out
}

/// Detects dangerous/irreversible commands forbidden in `case-gate` minimal reproduction blocks.
/// @outputs: 2
pub fn gate_check_case_danger_cmd(cmd: &str) -> bool {
    let low = cmd.to_ascii_lowercase();
    let norm = low.split_whitespace().collect::<Vec<_>>().join(" ");
    if norm.contains("--no-verify") || norm.contains("hookspath") || norm.contains("git push")
        || norm.contains("git reset --hard") || norm.contains("git clean")
        || norm.contains("mkfs") || norm.contains("shutdown") || norm.contains("reboot")
        || norm.contains("> /dev/") || norm.contains(">/dev/")
    {
        return true;
    }
    let toks: Vec<&str> = low.split(|c: char| c.is_whitespace() || c == ';' || c == '&' || c == '|')
        .filter(|t| !t.is_empty()).collect();
    let has_rm_r = toks.iter().any(|t| t.rsplit('/').next() == Some("rm"))
        && toks.iter().any(|t| t.starts_with('-') && t.contains('r'));
    let has_curl = toks.iter().any(|t| t.rsplit('/').next() == Some("curl"));
    let has_curl_mut = has_curl && (norm.contains("post") || norm.contains("put")
        || norm.contains("delete") || norm.contains("patch")
        || toks.iter().any(|t| *t == "-d" || t.starts_with("--data")));
    has_rm_r || has_curl_mut
}

/// Verifies append-only monotonic subsequence of `head_text` inside `cur_text` (ignoring `- 狀態:` lines).
/// @outputs: 2
pub fn gate_check_case_append_only(head_text: &str, cur_text: &str) -> Option<String> {
    let old: Vec<&str> = head_text
        .lines()
        .filter(|ln| {
            let t = ln.trim_start();
            !(t.starts_with("- 狀態:") || t.starts_with("- 狀態："))
        })
        .collect();
    let mut i = 0usize;
    for ln in cur_text.lines() {
        if i < old.len() && ln == old[i] {
            i += 1;
        }
    }
    if i < old.len() {
        Some(old[i].chars().take(40).collect())
    } else {
        None
    }
}

/// Computes two-sided Wilson 95% `(lower, upper)` bounds (`z = 1.96`) for model-license scoring.
/// @outputs: 2
/// @domain: k [0..1000000000]
/// @domain: n [1..1000000000]
pub fn gate_wilson_95_bounds(k: u64, n: u64) -> Option<(f64, f64)> {
    if n < 1 || n > 1_000_000_000 || k > n {
        return None;
    }
    let z = 1.96f64;
    let nf = n as f64;
    let p = (k as f64) / nf;
    let z2 = z * z;
    let denom = 1.0 + z2 / nf;
    let center = p + z2 / (2.0 * nf);
    let half = z * (p * (1.0 - p) / nf + z2 / (4.0 * nf * nf)).sqrt();
    Some((((center - half) / denom).clamp(0.0, 1.0), ((center + half) / denom).clamp(0.0, 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_norm_and_bold_phrases() {
        assert_eq!(gate_norm_rule_text("「測試」：ABC 123"), "測試ABC123");
        let phrases = gate_extract_bold_phrases("這是**核心條文測試**、**Tier 3 憲法**與**T12-1**、**R09-1**及**核心**。");
        assert_eq!(phrases, vec!["核心條文測試".to_string(), "Tier 3 憲法".to_string()]);
    }

    /// @outputs: 1
    #[test]
    fn test_case_danger_and_append_only() {
        assert!(gate_check_case_danger_cmd("git commit --no-verify"));
        assert!(gate_check_case_danger_cmd("rm -rf /tmp/x"));
        assert!(gate_check_case_danger_cmd("echo ok;rm -rf /tmp/x"));
        assert!(gate_check_case_danger_cmd("/bin/rm -rf /tmp/x"));
        assert!(gate_check_case_danger_cmd("git  reset --hard HEAD"));
        assert!(gate_check_case_danger_cmd("curl -d x http://localhost"));
        assert!(gate_check_case_danger_cmd("echo x >/dev/sda"));
        assert!(!gate_check_case_danger_cmd("python3 scripts/safety-gate.py --root ."));
        assert_eq!(gate_check_case_append_only("- 狀態：懸置中\n## 一句話\nabc", "- 狀態：已解決\n## 一句話\nabc\nextra"), None);
        assert!(gate_check_case_append_only("## 一句話\nabc", "## 一句話\nchanged").is_some());
    }

    /// @outputs: 1
    #[test]
    fn test_wilson_95_bounds_and_guards() {
        let (lo, hi) = gate_wilson_95_bounds(0, 5).unwrap_or((1.0, 1.0));
        assert!(lo == 0.0 && hi < 0.45);
        assert!(gate_wilson_95_bounds(6, 5).is_none());
        assert!(gate_wilson_95_bounds(0, 0).is_none());
    }
}

// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/hook_guard_policy — Pure Hook Brevity/Quote Filter, Shell Splitter, Temp/Rel Path Normalizer, & MSA Verdict Evaluator
// - Inputs: Prompt text, shell command strings, file/root paths, MSA counts
// - Outputs: Deterministic booleans, command slices, normalized relative paths, MSA (gauge, product) labels
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

/// Strips quoted spans (`「...」`, `『...』`, `“...”`, `"..."`) from `prompt`.
/// @outputs: 1
fn strip_quoted_spans(prompt: &str) -> String {
    let pairs = [('「', '」'), ('『', '』'), ('“', '”'), ('"', '"')];
    let mut out = String::with_capacity(prompt.len());
    let chars: Vec<char> = prompt.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let close_ch = pairs.iter().find(|&&(op, _)| op == chars[i]).map(|&(_, cl)| cl);
        let Some(cl) = close_ch else { out.push(chars[i]); i += 1; continue; };
        let mut j = i + 1;
        while j < chars.len() && chars[j] != cl { j += 1; }
        i = if j < chars.len() { j + 1 } else { i + 1 };
    }
    out
}

/// Checks if any non-negated brevity keyword appears in `text`.
/// @outputs: 2
fn has_unnegated_brief_kw(text: &str, kw: &str) -> bool {
    let negs = ["不要", "別", "不用", "不必", "不需要"];
    for (idx, _) in text.match_indices(kw) {
        let prefix: String = text[..idx].chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
        if !negs.iter().any(|n| prefix.contains(n)) { return true; }
    }
    false
}

/// Returns true if `prompt` explicitly requests brief questioning (not negated, not quoted).
/// @outputs: 2
pub fn hook_asked_brief(prompt: &str) -> bool {
    let text = strip_quoted_spans(prompt);
    let keys = [
        "一句話問", "一句話就好", "一句就好", "用一句話", "簡短地問",
        "簡短問", "簡單問", "直接問", "只要選項", "選項就好", "不要多寫", "別多寫", "一行就好",
    ];
    keys.iter().any(|kw| has_unnegated_brief_kw(&text, kw))
}

/// Splits a shell command line on `&&`, `||`, `;`, `|`, `&`, `\n` outside quotes (UTF-8 safe).
/// @outputs: 1
pub fn hook_split_shell_commands(cmd: &str) -> Vec<String> {
    let (mut out, mut cur, mut quote, mut esc) = (Vec::new(), String::new(), '\0', false);
    let chars: Vec<char> = cmd.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if esc { cur.push(c); esc = false; i += 1; continue; }
        if c == '\\' && quote != '\'' { cur.push(c); esc = true; i += 1; continue; }
        if (c == '\'' || c == '"') && (quote == '\0' || quote == c) {
            quote = if quote == '\0' { c } else { '\0' };
            cur.push(c); i += 1; continue;
        }
        let two = quote == '\0' && i + 1 < chars.len() && ((c == '&' && chars[i + 1] == '&') || (c == '|' && chars[i + 1] == '|'));
        let sep = quote == '\0' && (two || c == ';' || c == '|' || c == '&' || c == '\n');
        if sep {
            if !cur.trim().is_empty() { out.push(cur.trim().to_string()); }
            cur.clear();
            i += if two { 2 } else { 1 };
            continue;
        }
        cur.push(c);
        i += 1;
    }
    if !cur.trim().is_empty() { out.push(cur.trim().to_string()); }
    out
}

/// Lexically normalizes `/` path segments (collapsing `.` and `..`); returns `None` if `..` escapes root.
/// @outputs: 2
fn clean_lexical_path(p: &str, abs: bool) -> Option<String> {
    let mut stack: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        if seg.is_empty() || seg == "." { continue; }
        if seg == ".." && stack.pop().is_none() { return None; }
        if seg != ".." { stack.push(seg); }
    }
    if abs { Some(format!("/{}", stack.join("/"))) } else { Some(stack.join("/")) }
}

/// Checks whether a normalized lowercase Windows-absolute path points inside a real temp subdir.
/// @outputs: 2
fn is_win_temp_root(clean: &str) -> bool {
    let b = clean.as_bytes();
    if b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'/' {
        return false;
    }
    let Some(rest) = clean.get(3..) else { return false; };
    if let Some(sub) = rest.strip_prefix("windows/temp/") { return !sub.is_empty(); }
    if let Some(sub) = rest.strip_prefix("temp/") { return !sub.is_empty(); }
    let Some(after_users) = rest.strip_prefix("users/") else { return false; };
    let Some((user, tail)) = after_users.split_once('/') else { return false; };
    let Some(sub) = tail.strip_prefix("appdata/local/temp/") else { return false; };
    !user.is_empty() && !sub.is_empty()
}

/// Returns true if `p` points strictly inside a standard temporary directory (after resolving `..`).
/// @outputs: 2
pub fn hook_is_temp_path(p: &str) -> bool {
    let norm = p.trim().replace('\\', "/").to_ascii_lowercase();
    let nb = norm.as_bytes();
    let orig_win_abs = nb.len() >= 3 && nb[0].is_ascii_alphabetic() && nb[1] == b':' && nb[2] == b'/';
    if orig_win_abs {
        let Some(cleaned) = clean_lexical_path(&norm[2..], true) else { return false; };
        let mut full = format!("{}{}", &norm[..2], cleaned);
        if !full.ends_with('/') { full.push('/'); }
        return is_win_temp_root(&full);
    }
    let Some(mut clean) = clean_lexical_path(&norm, norm.starts_with('/')) else { return false; };
    if !clean.ends_with('/') { clean.push('/'); }
    let roots = ["/tmp/", "/var/tmp/", "/private/tmp/", "/var/folders/", "/private/var/folders/"];
    roots.iter().any(|r| clean.starts_with(r) && clean.len() > r.len())
}

/// Normalizes `fp` relative to `root` (`/`-separated), collapsing `.`/`..` and returning `None` if outside `root`.
/// @outputs: 2
pub fn hook_normalize_rel_path(fp: &str, root: &str, is_windows: bool) -> Option<String> {
    let norm = |s: &str| -> String {
        let mut t = s.trim().replace('\\', "/");
        let b = t.as_bytes();
        if is_windows && b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b'/' {
            t = format!("{}:/{}", b[1] as char, &t[3..]);
        }
        if is_windows { t.to_ascii_lowercase() } else { t }
    };
    let r = norm(root);
    if r.is_empty() { return None; }
    let rb = r.as_bytes();
    let r_win_abs = rb.len() >= 3 && rb[0].is_ascii_alphabetic() && rb[1] == b':' && rb[2] == b'/';
    if !r.starts_with('/') && !r_win_abs { return None; }
    let clean_r = if r_win_abs { format!("{}{}", &r[..2], clean_lexical_path(&r[2..], true)?) } else { clean_lexical_path(&r, true)? };
    if clean_r == "/" || (r_win_abs && clean_r.len() == 3) { return None; }
    let f = norm(fp);
    if f.is_empty() { return None; }
    let fb = f.as_bytes();
    let is_win_abs = fb.len() >= 3 && fb[0].is_ascii_alphabetic() && fb[1] == b':' && fb[2] == b'/';
    let is_win_drive_rel = fb.len() >= 2 && fb[0].is_ascii_alphabetic() && fb[1] == b':' && !is_win_abs;
    if is_win_drive_rel { return None; }
    if !f.starts_with('/') && !is_win_abs {
        let rel = clean_lexical_path(&f, false)?;
        return if rel.is_empty() { None } else { Some(rel) };
    }
    let clean_f = if is_win_abs { format!("{}{}", &f[..2], clean_lexical_path(&f[2..], true)?) } else { clean_lexical_path(&f, true)? };
    let prefix = format!("{}/", clean_r.trim_end_matches('/'));
    clean_f.strip_prefix(&prefix).filter(|s| !s.is_empty()).map(|s| s.to_string())
}

/// Evaluates MSA `(gauge_verdict, product_verdict)` from tier and standard/challenge/product counts.
/// @outputs: 2
/// @domain: std_total [0..1000000]
/// @domain: std_fails [0..1000000]
/// @domain: chal_total [0..1000000]
/// @domain: chal_caught [0..1000000]
/// @domain: prod_fails [0..1000000]
pub fn hook_eval_msa_verdict(
    tier: &str,
    same_agent_ok: bool,
    std_total: u32,
    std_fails: u32,
    chal_total: u32,
    chal_caught: u32,
    prod_fails: u32,
) -> Option<(&'static str, &'static str)> {
    if std_total > 1_000_000 || std_fails > 1_000_000 || chal_total > 1_000_000
        || chal_caught > 1_000_000 || prod_fails > 1_000_000 || std_fails > std_total || chal_caught > chal_total
    {
        return None;
    }
    let broken = !same_agent_ok || std_fails > 0 || std_total == 0 || chal_total == 0;
    let is_lenient = tier.eq_ignore_ascii_case("relaxed") || tier.eq_ignore_ascii_case("standard");
    let gauge = if broken {
        "🔴 量具壞了"
    } else if chal_caught < chal_total {
        if !is_lenient || chal_caught == 0 { "🔴 量具需重做" } else { "🟡 量具降級" }
    } else {
        "🟢 量具合格"
    };
    let product = if gauge.starts_with("🔴") {
        "⚪ 產品未量測"
    } else if prod_fails > 0 {
        "🔴 產品不合格"
    } else {
        "🟢 產品合格"
    };
    Some((gauge, product))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_asked_brief_quote_and_negation() {
        assert!(hook_asked_brief("請用一句話問我"));
        assert!(!hook_asked_brief("不要簡短問，請講清楚"));
        assert!(!hook_asked_brief("他說「簡短問」但我不要"));
    }

    /// @outputs: 1
    #[test]
    fn test_shell_split_temp_and_rel_path() {
        let parts = hook_split_shell_commands("echo 測試 && git commit -m \"a;b\" & rm -rf /tmp/x");
        assert_eq!(parts, vec!["echo 測試", "git commit -m \"a;b\"", "rm -rf /tmp/x"]);
        assert!(hook_is_temp_path("/tmp/build/out"));
        assert!(!hook_is_temp_path("/tmp/../etc/passwd"));
        assert_eq!(hook_normalize_rel_path("/c/Repo/src/a.rs", "C:\\Repo", true), Some("src/a.rs".to_string()));
        assert_eq!(hook_normalize_rel_path("/repo/../../etc/passwd", "/repo", false), None);
        assert_eq!(hook_normalize_rel_path("/etc/passwd", "/repo", false), None);
    }

    /// @outputs: 1
    #[test]
    fn test_msa_verdict_matrix_and_guards() {
        assert_eq!(hook_eval_msa_verdict("Regulatory", false, 10, 0, 6, 6, 0), Some(("🔴 量具壞了", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("Regulatory", true, 10, 0, 0, 0, 0), Some(("🔴 量具壞了", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("Regulatory", true, 10, 0, 6, 5, 0), Some(("🔴 量具需重做", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("Regulatory", true, 10, 0, 6, 6, 0), Some(("🟢 量具合格", "🟢 產品合格")));
        assert!(hook_eval_msa_verdict("Regulatory", true, 5, 6, 1, 1, 0).is_none());
    }

    /// Regression tests for Experiment A defects Q8a, Q8b, Q9, and Q10b.
    /// @outputs: 1
    #[test]
    fn test_exp_a_hook_guard_regressions() {
        // Q8a: empty, bare-root, and relative root rejected for absolute paths
        assert_eq!(hook_normalize_rel_path("/etc/passwd", "", false), None);
        assert_eq!(hook_normalize_rel_path("/etc/passwd", "/", false), None);
        assert_eq!(hook_normalize_rel_path("/etc/passwd", "rel", false), None);
        // Q8b: Windows drive-relative paths rejected
        assert_eq!(hook_normalize_rel_path("C:secret", "C:\\Repo", true), None);
        assert_eq!(hook_normalize_rel_path("C:", "C:\\Repo", true), None);
        // Q9: strict Windows temp root matching
        assert!(!hook_is_temp_path("/home/u/appdata/local/temp/payload"));
        assert!(!hook_is_temp_path("C:\\Users\\Alice\\sub\\AppData\\Local\\Temp\\x"));
        assert!(hook_is_temp_path("C:\\Users\\Alice\\AppData\\Local\\Temp\\x"));
        assert!(hook_is_temp_path("C:\\Windows\\Temp\\x"));
        // Q10b: case-insensitive fail-closed tier + zero-catch challenge always red
        assert_eq!(hook_eval_msa_verdict("regulatory", true, 10, 0, 6, 0, 0), Some(("🔴 量具需重做", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("unknown", true, 10, 0, 6, 5, 0), Some(("🔴 量具需重做", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("relaxed", true, 10, 0, 6, 0, 0), Some(("🔴 量具需重做", "⚪ 產品未量測")));
        assert_eq!(hook_eval_msa_verdict("relaxed", true, 10, 0, 6, 1, 0), Some(("🟡 量具降級", "🟢 產品合格")));
        // Promoted wildcard-kid Shots #3, #4, #5
        assert_eq!(hook_normalize_rel_path(" /etc/passwd", "/repo", false), None);
        assert_eq!(hook_normalize_rel_path(" C:secret", "C:\\Repo", true), None);
        assert_eq!(hook_normalize_rel_path(".", "/repo", false), None);
        assert_eq!(hook_normalize_rel_path("./sub/..", "/repo", false), None);
        assert_eq!(hook_normalize_rel_path("src/a.rs", "", false), None);
        assert_eq!(hook_normalize_rel_path("src/a.rs", "/", false), None);
        assert_eq!(hook_normalize_rel_path("src/a.rs", "rel", false), None);
        assert!(!hook_is_temp_path("/tmp"));
        assert!(!hook_is_temp_path("C:\\Windows\\Temp"));
        assert!(!hook_is_temp_path("a/../C:/Windows/Temp/x"));
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// Proves `hook_eval_msa_verdict` fail-safe and green/red product invariants over all counts and tier classes.
    /// @outputs: 1
    #[kani::proof]
    #[kani::unwind(16)]
    fn kani_verify_hook_eval_msa_verdict_failsafe() {
        let tiers = [
            "Regulatory", "regulatory", "Strict", "strict",
            "Standard", "Relaxed", "unknown", "",
        ];
        let idx: usize = kani::any();
        kani::assume(idx < tiers.len());
        let (same_ok, st, sf, ct, cc, pf): (bool, u32, u32, u32, u32, u32) = (
            kani::any(), kani::any(), kani::any(), kani::any(), kani::any(), kani::any(),
        );
        let res = hook_eval_msa_verdict(tiers[idx], same_ok, st, sf, ct, cc, pf);
        let invalid = st > 1_000_000 || sf > 1_000_000 || ct > 1_000_000
            || cc > 1_000_000 || pf > 1_000_000 || sf > st || cc > ct;
        if invalid { assert!(res.is_none()); return; }
        let Some((g, p)) = res else {
            // @safety-proof: valid counts checked above; Kani asserts unreachable None.
            assert!(false, "valid input returned None");
            return;
        };
        let (red, green, white) = ([0xF0u8, 0x9F, 0x94, 0xB4], [0xF0u8, 0x9F, 0x9F, 0xA2], [0xE2u8, 0x9A, 0xAA]);
        let broken = !same_ok || sf > 0 || st == 0 || ct == 0;
        let strict_tier = idx < 4 || idx >= 6;
        if broken || (cc < ct && (strict_tier || cc == 0)) {
            assert!(g.as_bytes().starts_with(&red) && p.as_bytes().starts_with(&white));
            return;
        }
        if cc == ct { assert!(g.as_bytes().starts_with(&green)); }
        if pf > 0 { assert!(p.as_bytes().starts_with(&red)); } else { assert!(p.as_bytes().starts_with(&green)); }
    }
}

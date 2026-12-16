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

/// Returns true if `p` points inside a standard temporary directory (after resolving `..`).
/// @outputs: 2
pub fn hook_is_temp_path(p: &str) -> bool {
    let norm = p.replace('\\', "/").to_ascii_lowercase();
    let Some(mut clean) = clean_lexical_path(&norm, norm.starts_with('/')) else { return false; };
    if !clean.ends_with('/') { clean.push('/'); }
    let roots = ["/tmp/", "/var/tmp/", "/private/tmp/", "/var/folders/", "/private/var/folders/"];
    roots.iter().any(|r| clean.starts_with(r)) || clean.contains("/appdata/local/temp/")
}

/// Normalizes `fp` relative to `root` (`/`-separated), collapsing `.`/`..` and returning `None` if outside `root`.
/// @outputs: 2
pub fn hook_normalize_rel_path(fp: &str, root: &str, is_windows: bool) -> Option<String> {
    let norm = |s: &str| -> String {
        let mut t = s.replace('\\', "/");
        let b = t.as_bytes();
        if is_windows && b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b'/' {
            t = format!("{}:/{}", b[1] as char, &t[3..]);
        }
        if is_windows { t.to_ascii_lowercase() } else { t }
    };
    let f = norm(fp);
    if f.is_empty() { return None; }
    let fb = f.as_bytes();
    let is_win_abs = fb.len() >= 3 && fb[0].is_ascii_alphabetic() && fb[1] == b':' && fb[2] == b'/';
    if !f.starts_with('/') && !is_win_abs {
        return clean_lexical_path(&f, false);
    }
    let clean_f = if is_win_abs { format!("{}{}", &f[..2], clean_lexical_path(&f[2..], true)?) } else { clean_lexical_path(&f, true)? };
    let r = norm(root);
    let rb = r.as_bytes();
    let r_win_abs = rb.len() >= 3 && rb[0].is_ascii_alphabetic() && rb[1] == b':' && rb[2] == b'/';
    let clean_r = if r_win_abs { format!("{}{}", &r[..2], clean_lexical_path(&r[2..], true)?) } else { clean_lexical_path(&r, true)? };
    let prefix = format!("{}/", clean_r.trim_end_matches('/'));
    clean_f.strip_prefix(&prefix).map(|s| s.to_string())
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
    let gauge = if broken {
        "🔴 量具壞了"
    } else if chal_caught < chal_total {
        if tier == "Regulatory" || tier == "Strict" { "🔴 量具需重做" } else { "🟡 量具降級" }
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
}

// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/polyglot_lint_core — Pure C/Kotlin/JS Lexical Stripper, Nesting Counter, HW-Fact Unit Parser, CVSS & CWE Classifier
// - Inputs: Source code strings, `@hw-fact` dimension strings, CVSS scores, CWE IDs
// - Outputs: Comment/literal-stripped source, nesting depth, mm values, severity & CWE family labels
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

/// Advances one character in `pl_strip_c_style_lexical` (`mode`: 0=code, 1=line, 2=block, 3=dquote, 4=squote, 5=tmpl, 6=triple).
/// @outputs: 1
fn pl_step_lexical(chars: &[char], i: usize, mode: &mut u8, esc: &mut bool, out: &mut String) -> usize {
    let (ch, next) = (chars[i], chars.get(i + 1).copied().unwrap_or('\0'));
    let next2 = chars.get(i + 2).copied().unwrap_or('\0');
    if *mode == 1 && ch == '\n' { out.push('\n'); *mode = 0; return 1; }
    if *mode == 1 { return 1; }
    if *mode == 2 {
        if ch == '\n' { out.push('\n'); }
        if ch == '*' && next == '/' { *mode = 0; return 2; }
        return 1;
    }
    if *mode == 6 {
        if ch == '\n' { out.push('\n'); }
        if ch == '"' && next == '"' && next2 == '"' { *mode = 0; return 3; }
        return 1;
    }
    if *mode == 3 || *mode == 4 || *mode == 5 {
        let q = if *mode == 3 { '"' } else if *mode == 4 { '\'' } else { '`' };
        if ch == '\n' { out.push('\n'); }
        if *esc { *esc = false; return 1; }
        if ch == '\\' { *esc = true; return 1; }
        if ch == q { *mode = 0; }
        return 1;
    }
    if ch == '/' && next == '/' { *mode = 1; return 2; }
    if ch == '/' && next == '*' { *mode = 2; return 2; }
    if ch == '"' && next == '"' && next2 == '"' { *mode = 6; out.push('"'); return 3; }
    if ch == '"' { *mode = 3; out.push('"'); return 1; }
    if ch == '\'' { *mode = 4; out.push('\''); return 1; }
    if ch == '`' { *mode = 5; out.push('`'); return 1; }
    out.push(ch);
    1
}

/// Strips `//`, `/* */`, `"..."`, `'...'`, `` `...` ``, and `"""..."""` while preserving `\n` and UTF-8.
/// @outputs: 1
pub fn pl_strip_c_style_lexical(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let (mut out, mut i, mut mode, mut esc) = (String::with_capacity(src.len()), 0usize, 0u8, false);
    while i < chars.len() {
        i += pl_step_lexical(&chars, i, &mut mode, &mut esc, &mut out);
    }
    out
}

/// Counts maximum control-flow brace nesting depth inside a C/Kotlin/JS function body.
/// @outputs: 1
pub fn pl_max_brace_nest(body: &str) -> u32 {
    let (mut depth, mut max_d, mut cf_stack) = (0i32, 0u32, Vec::<i32>::new());
    for raw in body.lines() {
        let t = raw.trim();
        let opens = t.bytes().filter(|&c| c == b'{').count() as i32;
        let closes = t.bytes().filter(|&c| c == b'}').count() as i32;
        let is_cf = (t.starts_with("if ") || t.starts_with("if(") || t.starts_with("for ") || t.starts_with("for(")
            || t.starts_with("while ") || t.starts_with("while(") || t.starts_with("switch ") || t.starts_with("when "))
            && opens > 0;
        depth += opens - closes;
        if is_cf { max_d = max_d.max((cf_stack.len() as u32) + 1); }
        if is_cf && opens > closes { cf_stack.push(depth); }
        cf_stack.retain(|&d| depth >= d);
    }
    max_d
}

/// Converts a hardware physical dimension (`mm`, `cm`, `mil`, `um`, `in`) to millimeters.
/// @outputs: 2
pub fn pl_parse_hwfact_mm(spec: &str) -> Option<f64> {
    let s = spec.trim().to_ascii_lowercase();
    let units = [("mm", 1.0), ("cm", 10.0), ("mil", 0.0254), ("um", 0.001), ("in", 25.4)];
    for (u, mul) in units {
        let Some(num_s) = s.strip_suffix(u) else { continue; };
        let v: f64 = num_s.trim().parse().ok()?;
        if v.is_finite() && v >= 0.0 { return Some(v * mul); }
        return None;
    }
    None
}

/// Maps CVSS numeric score (`0.0..=10.0`) to severity label (`summarize.py::score_to_severity` parity).
/// @outputs: 5
/// @domain: score [0.0..10.0]
pub fn pl_cvss_to_severity(score: f64) -> &'static str {
    if !score.is_finite() || score <= 0.0 || score > 10.0 { return "Unknown"; }
    if score >= 9.0 { "Critical" }
    else if score >= 7.0 { "High" }
    else if score >= 4.0 { "Medium" }
    else { "Low" }
}

/// Maps a numeric CWE ID to its security vulnerability family (`summarize.py::cwe_family` parity).
/// @outputs: 9
/// @domain: cwe_id [0..100000]
pub fn pl_cwe_family(cwe_id: u32) -> &'static str {
    if cwe_id > 100_000 { return "其他 / 未分類"; }
    match cwe_id {
        119 | 120 | 121 | 122 | 125 | 415 | 416 | 476 | 787 | 788 => "記憶體安全",
        77 | 78 | 79 | 89 | 91 | 94 | 917 => "注入類 (SQL/命令/XSS)",
        22 | 59 | 73 | 434 => "路徑與檔案存取",
        287 | 288 | 306 | 862 | 863 | 269 => "驗證與授權",
        295 | 310 | 326 | 327 | 328 | 347 => "加密弱點",
        502 | 611 | 776 | 1321 => "反序列化與資料解析",
        200 | 209 | 532 => "資訊洩漏",
        400 | 770 | 835 | 1333 => "阻斷服務",
        _ => "其他 / 未分類",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_strip_and_nest_depth() {
        let src = "int f() {\n  // if (a) {}\n  if (x) {\n    if (y) {\n      return 1;\n    }\n  }\n}\n";
        let clean = pl_strip_c_style_lexical(src);
        assert!(!clean.contains("if (a)"));
        assert_eq!(pl_max_brace_nest(&clean), 2);
    }

    /// @outputs: 1
    #[test]
    fn test_hwfact_mm_conversion_and_nan_guard() {
        let mil10 = pl_parse_hwfact_mm("10mil").expect("valid");
        assert!((mil10 - 0.254).abs() < 1e-6);
        assert!(pl_parse_hwfact_mm("NaNmm").is_none());
        assert!(pl_parse_hwfact_mm("-1mm").is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_cvss_and_cwe_family() {
        assert_eq!(pl_cvss_to_severity(9.8), "Critical");
        assert_eq!(pl_cvss_to_severity(f64::NAN), "Unknown");
        assert_eq!(pl_cwe_family(89), "注入類 (SQL/命令/XSS)");
        assert_eq!(pl_cwe_family(787), "記憶體安全");
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_utf8_and_triple_quote_and_template() {
        assert!(pl_strip_c_style_lexical("int 測() { return 1; }").contains("測"));
        let kt = "val s = \"\"\"hi\"\"\"\nvar leak = 1\n";
        assert!(pl_strip_c_style_lexical(kt).contains("var leak = 1"));
        let js = "const s = `/*`;\nvar g = 1;\n";
        assert!(pl_strip_c_style_lexical(js).contains("var g = 1"));
    }
}

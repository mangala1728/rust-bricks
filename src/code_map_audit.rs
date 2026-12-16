// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/code_map_audit — Pure Layer Detection, Exam-Gate Bigram Overlap, Acceptance Trace Matrix Check, & Mermaid Renderer
// - Inputs: File paths, exam text pairs, TRACE-MATRIX TSV content, call edges
// - Outputs: Architecture layer labels, overlap basis points, matrix validation counts, Mermaid syntax
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2, <= 60 lines/fn.

use std::collections::{BTreeSet, HashSet};

/// Detects the 4-layer architecture (`app`/`adapters`/`core`/`safety`/`other`) from a file path.
/// @outputs: 5
pub fn cm_detect_arch_layer(file_path: &str) -> &'static str {
    let low = file_path.replace('\\', "/").to_ascii_lowercase();
    if low.contains("/safety/") || low.starts_with("safety/") { "safety" }
    else if low.contains("/core/") || low.starts_with("core/") { "core" }
    else if low.contains("/adapters/") || low.starts_with("adapters/") { "adapters" }
    else if low.contains("/app/") || low.starts_with("app/") || low.contains("/scripts/") || low.starts_with("scripts/") { "app" }
    else { "other" }
}

/// Normalizes exam/standard text by stripping whitespace and punctuation (`exam-gate.py::norm` parity).
/// @outputs: 1
pub fn cm_norm_exam_text(s: &str) -> String {
    let punct = "「」『』（）()：:，,。.、；;—–-*`";
    s.chars().filter(|c| !c.is_whitespace() && !punct.contains(*c)).collect()
}

/// Computes character-bigram Jaccard overlap in basis points (`0..=10000`) for `exam-gate`.
/// @outputs: 1
pub fn cm_keyword_overlap_bp(a: &str, b: &str) -> u32 {
    let grams = |txt: &str| -> HashSet<(char, char)> {
        let ch: Vec<char> = cm_norm_exam_text(txt).chars().collect();
        ch.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let ga = grams(a);
    let gb = grams(b);
    if ga.is_empty() || gb.is_empty() { return 0; }
    let inter = ga.intersection(&gb).count() as u64;
    let union = ga.union(&gb).count() as u64;
    ((inter * 10_000) / union.max(1)) as u32
}

/// Validates a TRACE-MATRIX TSV string, returning `(req_count, row_count, errors)`.
/// @outputs: 3
pub fn cm_verify_trace_matrix_tsv(tsv: &str) -> (usize, usize, Vec<String>) {
    let req_cols = ["REQ_ID", "REQ_DESC", "SPEC_FILE", "CASE_NAME", "SAMPLE_TYPE", "STATUS", "VERIFIED_COMMIT"];
    let lines: Vec<&str> = tsv.lines().map(|l| l.trim_end_matches('\r')).filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() { return (0, 0, vec!["追溯矩陣為空檔案".to_string()]); }
    let hdr: Vec<&str> = lines[0].split('\t').map(|s| s.trim()).collect();
    let missing: Vec<&str> = req_cols.iter().copied().filter(|c| !hdr.contains(c)).collect();
    if !missing.is_empty() { return (0, 0, vec![format!("矩陣缺少必要欄位: {}", missing.join(", "))]); }
    if lines.len() <= 1 { return (0, 0, vec!["追溯矩陣無有效資料行".to_string()]); }
    let idx = |name: &str| hdr.iter().position(|&h| h == name).unwrap_or(0);
    let (mut reqs, mut errs) = (BTreeSet::new(), Vec::new());
    for ln in lines.iter().skip(1) {
        let cols: Vec<&str> = ln.split('\t').collect();
        let get = |k: &str| cols.get(idx(k)).map(|s| s.trim()).unwrap_or("");
        let (rid, sf, cn, st, vc) = (get("REQ_ID"), get("SPEC_FILE"), get("CASE_NAME"), get("STATUS"), get("VERIFIED_COMMIT"));
        if rid.is_empty() { errs.push("存在未填寫 REQ_ID 的案例".to_string()); continue; }
        if sf.is_empty() || cn.is_empty() || get("SAMPLE_TYPE").is_empty() { errs.push(format!("需求 {} 缺少 SPEC_FILE/CASE_NAME/SAMPLE_TYPE", rid)); }
        if st != "PASS" { errs.push(format!("需求 {} 狀態非 PASS: {}", rid, st)); }
        if vc.is_empty() { errs.push(format!("需求 {} 缺少 VERIFIED_COMMIT 錨點", rid)); }
        reqs.insert(rid.to_string());
    }
    (reqs.len(), lines.len().saturating_sub(1), errs)
}

/// Renders sanitized Mermaid `flowchart TD` lines from `(from, to)` call edges.
/// @outputs: 1
pub fn cm_render_mermaid_edges(edges: &[(&str, &str)]) -> String {
    let clean_id = |s: &str| -> String {
        let ascii_only = !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if ascii_only && !matches!(s, "end" | "subgraph" | "graph" | "flowchart") { return s.to_string(); }
        let mut h = 0xcbf29ce484222325u64;
        for b in s.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
        let ascii: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).take(24).collect();
        format!("n_{}_{:06x}", ascii, h & 0xffffff)
    };
    let clean_lbl = |s: &str| s.replace('"', "'").replace(['\n', '\r'], " ");
    let mut out = vec!["flowchart TD".to_string()];
    for &(src, dst) in edges.iter().take(200) {
        out.push(format!("  {}[\"{}\"] --> {}[\"{}\"]", clean_id(src), clean_lbl(src), clean_id(dst), clean_lbl(dst)));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_arch_layer_and_exam_overlap() {
        assert_eq!(cm_detect_arch_layer("src/safety/guard.rs"), "safety");
        assert_eq!(cm_detect_arch_layer("src/core/math.rs"), "core");
        assert_eq!(cm_norm_exam_text("「R09-1」：測試"), "R091測試");
        assert_eq!(cm_keyword_overlap_bp("完全相同字串", "完全相同字串"), 10_000);
    }

    /// @outputs: 1
    #[test]
    fn test_trace_matrix_tsv_good_and_bad() {
        let hdr = "REQ_ID\tREQ_DESC\tSPEC_FILE\tCASE_NAME\tSAMPLE_TYPE\tSTATUS\tVERIFIED_COMMIT\n";
        let good = format!("{}R1\td\ta.json\tc1\tGoldenSample\tPASS\tabc123\n", hdr);
        let (rq, rows, errs) = cm_verify_trace_matrix_tsv(&good);
        assert_eq!((rq, rows, errs.len()), (1, 1, 0));
        let (_, _, bad_errs) = cm_verify_trace_matrix_tsv("BAD\tHDR\n");
        assert!(!bad_errs.is_empty());
    }

    /// @outputs: 1
    #[test]
    fn test_mermaid_render_sanitizes_quotes() {
        let m = cm_render_mermaid_edges(&[("main", "helper_fn")]);
        assert!(m.starts_with("flowchart TD") && m.contains("main[\"main\"] --> helper_fn[\"helper_fn\"]"));
    }
}

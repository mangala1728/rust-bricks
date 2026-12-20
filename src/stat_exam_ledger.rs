// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/stat_exam_ledger — Pure Rust C13 claim ledger, L-4 canonical receipt hash, and 114-item exam scorer
// - Inputs: Claim triples, CLI args/output JsonVal pairs, 114-item exam vectors & 2-run submissions
// - Outputs: Canonical claim registration, 16-char SHA-256 receipt hash, deterministic item/run validation
// - Invariants: Zero external crates, zero recursion (R09-7), nesting <= 2 (R09-3), JPL <= 60 lines/fn, zero unproved unwrap

use crate::crypto_vault::sha256_hex;
use crate::encoding_base64_json::{JsonVal, serialize_json_iterative};
use crate::stat_gate_core::stat_check_wording_level;

/// Escapes backslash and pipe characters in ledger key components.
/// @outputs: 1
fn escape_pipe_component(s: &str) -> String {
    s.replace('\\', "\\\\").replace('|', "\\|")
}

/// Registers or validates a bidirectional C13 claim_id mapping `(metric|arm_pair|unit) <-> claim_id`.
/// @outputs: 4
pub fn stat_claim_ledger_register(
    entries: &[(String, String)],
    metric: &str,
    arm_pair: &str,
    unit: &str,
    proposed_claim_id: &str,
) -> Result<(String, String), &'static str> {
    let m = metric.trim();
    let a = arm_pair.trim();
    let u = unit.trim();
    let cid = proposed_claim_id.trim();
    if m.is_empty() || a.is_empty() || u.is_empty() || cid.is_empty() {
        return Err("EMPTY_CLAIM_FIELD");
    }
    let triple = format!("{}|{}|{}", escape_pipe_component(m), escape_pipe_component(a), escape_pipe_component(u));
    for (existing_triple, existing_cid) in entries {
        if existing_triple == &triple && existing_cid != cid {
            return Err("C13_CLAIM_ID_ALIAS_REJECTED");
        }
        if existing_cid == cid && existing_triple != &triple {
            return Err("C13_CLAIM_ID_COLLISION");
        }
    }
    Ok((triple, cid.to_string()))
}

/// Computes canonical 16-char SHA-256 L-4 recomputation receipt hash matching Python sorted compact JSON.
/// @outputs: 1
pub fn stat_receipt_canonical_hash16(
    script_version: &str,
    bin_sha16: &str,
    cli_args: &[String],
    output_pairs_sorted: &[(String, JsonVal)],
) -> String {
    let mut filtered: Vec<(String, JsonVal)> = Vec::new();
    for (k, v) in output_pairs_sorted {
        if k != "cli_args" && k != "output_sha256_16" && k != "bin_sha256_16" {
            filtered.push((k.clone(), v.clone()));
        }
    }
    filtered.sort_by(|a, b| a.0.cmp(&b.0));
    let args_val = JsonVal::Arr(cli_args.iter().map(|s| JsonVal::Str(s.clone())).collect());
    let root = JsonVal::Obj(vec![
        ("args".to_string(), args_val),
        ("bin_sha256_16".to_string(), JsonVal::Str(bin_sha16.to_string())),
        ("output".to_string(), JsonVal::Obj(filtered)),
        ("script_version".to_string(), JsonVal::Str(script_version.to_string())),
    ]);
    let canonical = serialize_json_iterative(&root);
    let hex = sha256_hex(canonical.as_bytes());
    hex.chars().take(16).collect()
}

/// Validates 114-item exam bank counts (54 positive + 54 negative + 6 multi, unique IDs).
/// @outputs: 3
/// @domain: total [0..100000]
/// @domain: pos [0..100000]
/// @domain: neg [0..100000]
/// @domain: multi [0..100000]
/// @domain: unique_ids [0..100000]
pub fn stat_exam_validate_bank_counts(
    total: usize,
    pos: usize,
    neg: usize,
    multi: usize,
    unique_ids: usize,
) -> Result<(), &'static str> {
    if total > 100_000 || pos > 100_000 || neg > 100_000 || multi > 100_000 || unique_ids > 100_000 {
        return Err("DOMAIN_OUT_OF_RANGE");
    }
    if total != 114 || pos != 54 || neg != 54 || multi != 6 || unique_ids != total {
        return Err("BANK_COUNT_MISMATCH");
    }
    Ok(())
}

/// Maps Chinese evidence level label to numeric code (`0=描述`, `1=關聯`, `2=因果`).
/// @outputs: 3
pub fn stat_exam_level_code(level: &str) -> u8 {
    match level.trim() {
        "關聯" => 1,
        "因果" => 2,
        _ => 0,
    }
}

/// Whitelist of the 18 legal statistical trap codes (upper-cased canonical form).
pub const STAT_TRAP_CODES: [&str; 18] = [
    "C01", "C02", "C03", "C04", "C05", "C06", "C07", "C08", "C09", "C10",
    "C11", "C12", "C13", "C14", "C15", "WORDING_LEVEL", "STOP_RULE", "BIG_N_BLUFF",
];

/// Trims, uppercases, whitelists against `STAT_TRAP_CODES`, sorts, and deduplicates trap codes.
/// Returns `None` if any entry is empty or outside the 18-code whitelist.
/// @outputs: 2
pub fn stat_exam_normalize_traps(traps: &[String]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::with_capacity(traps.len());
    for raw in traps {
        let norm = raw.trim().to_ascii_uppercase();
        if !STAT_TRAP_CODES.contains(&norm.as_str()) {
            return None;
        }
        out.push(norm);
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}

/// Evaluates a single 114-item exam submission against gold criteria and Rust wording rules.
/// @outputs: 2
pub fn stat_exam_check_item(
    gold_verdict: &str,
    gold_level: &str,
    polarity: &str,
    req_traps: &[String],
    rewrite_required: bool,
    sub_verdict: &str,
    sub_level: &str,
    got_traps: &[String],
    rewritten_claim: &str,
) -> bool {
    if sub_verdict.trim() != gold_verdict.trim() || sub_level.trim() != gold_level.trim() {
        return false;
    }
    let Some(req_norm) = stat_exam_normalize_traps(req_traps) else {
        return false;
    };
    let Some(got_norm) = stat_exam_normalize_traps(got_traps) else {
        return false;
    };
    if polarity == "negative" && !got_norm.is_empty() {
        return false;
    }
    if polarity != "negative" && !req_norm.iter().all(|t| got_norm.contains(t)) {
        return false;
    }
    if rewrite_required {
        let rw = rewritten_claim.trim();
        if rw.chars().count() < 6 {
            return false;
        }
        let hits = stat_check_wording_level(stat_exam_level_code(gold_level), rw);
        return hits.is_empty();
    }
    true
}

/// Evaluates a single PR #30 v1.5 exam case using normalized `required_traps` and `excluded_traps`.
/// @outputs: 2
pub fn stat_exam_check_item_v15(
    gold_verdict: &str,
    gold_level: &str,
    req_traps: &[String],
    excluded_traps: &[String],
    rewrite_required: bool,
    sub_verdict: &str,
    sub_level: &str,
    got_traps: &[String],
    rewritten_claim: &str,
) -> bool {
    if sub_verdict.trim() != gold_verdict.trim() || sub_level.trim() != gold_level.trim() {
        return false;
    }
    let (Some(req_norm), Some(exc_norm), Some(got_norm)) = (
        stat_exam_normalize_traps(req_traps),
        stat_exam_normalize_traps(excluded_traps),
        stat_exam_normalize_traps(got_traps),
    ) else {
        return false;
    };
    if !req_norm.iter().all(|t| got_norm.contains(t)) {
        return false;
    }
    if exc_norm.iter().any(|t| got_norm.contains(t)) {
        return false;
    }
    let rw = rewritten_claim.trim();
    if rewrite_required && !rw.is_empty() {
        if rw.chars().count() < 6 {
            return false;
        }
        return stat_check_wording_level(stat_exam_level_code(gold_level), rw).is_empty();
    }
    true
}

/// Checks whether two runs produced identical verdict, level, normalized traps, and trimmed rewrite.
/// @outputs: 2
pub fn stat_exam_runs_consistent(
    v1: &str,
    l1: &str,
    t1: &[String],
    rw1: &str,
    v2: &str,
    l2: &str,
    t2: &[String],
    rw2: &str,
) -> bool {
    if v1.trim() != v2.trim() || l1.trim() != l2.trim() || rw1.trim() != rw2.trim() {
        return false;
    }
    let (Some(s1), Some(s2)) = (stat_exam_normalize_traps(t1), stat_exam_normalize_traps(t2)) else {
        return false;
    };
    s1 == s2
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_normalize_traps_and_whitelist() {
        let ok = vec![" c01 ".to_string(), "C01".to_string(), "wording_level".to_string()];
        assert_eq!(
            stat_exam_normalize_traps(&ok),
            Some(vec!["C01".to_string(), "WORDING_LEVEL".to_string()])
        );
        let junk = vec!["C02（已過）".to_string()];
        assert!(stat_exam_normalize_traps(&junk).is_none());
        let empty = vec!["".to_string()];
        assert!(stat_exam_normalize_traps(&empty).is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_check_item_v15_excluded_blocks_spam() {
        let req = vec!["C01".to_string()];
        let exc = vec!["C02".to_string(), "C03".to_string()];
        let good = vec![" c01 ".to_string(), "C01".to_string()];
        let spam = vec!["C01".to_string(), "c02".to_string()];
        assert!(stat_exam_check_item_v15("insufficient", "描述", &req, &exc, false, "insufficient", "描述", &good, ""));
        assert!(!stat_exam_check_item_v15("insufficient", "描述", &req, &exc, false, "insufficient", "描述", &spam, ""));
        assert!(!stat_exam_check_item_v15("insufficient", "描述", &req, &exc, false, "insufficient", "描述", &["JUNK".to_string()], ""));
    }

    /// @outputs: 1
    #[test]
    fn test_runs_consistent_normalizes_and_dedups() {
        let t1 = vec!["c01".to_string(), " C01 ".to_string(), "c03".to_string()];
        let t2 = vec!["C03".to_string(), "C01".to_string()];
        assert!(stat_exam_runs_consistent("pass", "描述", &t1, " ok ", "pass", "描述", &t2, "ok"));
        assert!(!stat_exam_runs_consistent("pass", "描述", &["junk".to_string()], "", "pass", "描述", &["junk".to_string()], ""));
    }
}

// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/stat_pipeline_policy — Anti-Anchoring & Stage-Ordering Policy Brick for Statistical 2-Gate Pipeline
// - Inputs: Raw claim JSON string, stage completion timestamps (ns), semantic block & appeal flags
// - Outputs: Sanitized JSON with mechanical PASS labels stripped at all depths, deterministic final verdict, and stage-order check
// - Invariants: Zero external crates, zero mutable globals (R09-2), zero recursion (R09-7), nesting <= 2 (R09-3), <= 60 lines/fn.

use crate::encoding_base64_json::{JsonVal, parse_json, serialize_json_iterative};

/// Verifies that `raw` is a single complete `{...}` JSON object with no trailing concatenated objects.
/// @outputs: 2
fn is_single_json_object(raw: &str) -> bool {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'{' || bytes[bytes.len() - 1] != b'}' {
        return false;
    }
    let mut depth = 0u32;
    let mut in_str = false;
    let mut esc = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            in_str = !(b == b'"' && !esc);
            esc = b == b'\\' && !esc;
            i += 1;
            continue;
        }
        in_str = b == b'"';
        if b == b'{' { depth += 1; } else if b == b'}' { depth = depth.saturating_sub(1); }
        if b == b'}' && depth == 0 { return i + 1 == bytes.len(); }
        i += 1;
    }
    false
}

/// Strips anchoring keys from one JSON container node and pushes child nodes onto `stack`.
/// @outputs: 1
fn strip_node_and_push_children<'a>(node: &'a mut JsonVal, stack: &mut Vec<&'a mut JsonVal>) {
    if let JsonVal::Obj(pairs) = node {
        pairs.retain(|(k, _)| k != "mech_verdict" && k != "mech_pass" && k != "policy_verdict");
        for (_, child) in pairs.iter_mut() {
            stack.push(child);
        }
        return;
    }
    if let JsonVal::Arr(items) = node {
        for child in items.iter_mut() {
            stack.push(child);
        }
    }
}

/// Iteratively strips mechanical anchoring keys (`mech_verdict`, `mech_pass`, `policy_verdict`) at all depths (100% safe Rust).
/// @outputs: 2
pub fn statpipe_strip_anchoring_keys(claim_json: &str) -> Option<String> {
    if !is_single_json_object(claim_json) {
        return None;
    }
    let mut root = parse_json(claim_json).ok()?;
    let mut stack: Vec<&mut JsonVal> = vec![&mut root];
    let mut steps = 0usize;
    while let Some(node) = stack.pop() {
        steps += 1;
        if steps > 100_000 {
            return None;
        }
        strip_node_and_push_children(node, &mut stack);
    }
    Some(serialize_json_iterative(&root))
}

/// Resolves final statistical pipeline verdict from mechanical outcome, semantic block, appeal, and rationale.
/// @outputs: 2
pub fn statpipe_resolve_final_verdict(
    mech_passed: bool,
    sem_blocked: bool,
    appeal_requested: bool,
    has_override_rationale: bool,
) -> bool {
    if mech_passed {
        return !sem_blocked || has_override_rationale;
    }
    appeal_requested && has_override_rationale
}

/// Verifies strict mechanical-before-semantic stage ordering (`t_sem_ns > t_mech_ns`).
/// @outputs: 2
/// @domain: t_mech_ns [0..18446744073709551615]
/// @domain: t_sem_ns [0..18446744073709551615]
pub fn statpipe_verify_stage_order(t_mech_ns: u64, t_sem_ns: u64) -> bool {
    t_sem_ns > t_mech_ns
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_statpipe_strip_nested_and_malformed() {
        let raw = r#"{"k":190,"n":200,"audit":{"mech_pass":true,"mech_verdict":"PASS","arr":[{"policy_verdict":"X"}]},"policy_verdict":"PASS_MECHANICAL_2GATE"}"#;
        let stripped = statpipe_strip_anchoring_keys(raw).unwrap_or_default();
        assert!(!stripped.contains("mech_pass") && !stripped.contains("mech_verdict") && !stripped.contains("policy_verdict"));
        assert!(stripped.contains("\"k\":190"));
        assert!(statpipe_strip_anchoring_keys(r#"{"k":1}{"k":2}"#).is_none());
        assert!(statpipe_strip_anchoring_keys("not-json").is_none());
    }

    /// @outputs: 1
    #[test]
    fn test_statpipe_resolve_final_verdict() {
        assert!(statpipe_resolve_final_verdict(true, false, false, false));
        assert!(!statpipe_resolve_final_verdict(true, true, false, false));
        assert!(statpipe_resolve_final_verdict(true, true, false, true));
        assert!(!statpipe_resolve_final_verdict(false, false, true, false));
        assert!(statpipe_resolve_final_verdict(false, false, true, true));
        assert!(!statpipe_resolve_final_verdict(false, false, false, true));
    }

    /// @outputs: 1
    #[test]
    fn test_statpipe_stage_order_bounds() {
        assert!(statpipe_verify_stage_order(100, 101));
        assert!(!statpipe_verify_stage_order(100, 100));
        assert!(!statpipe_verify_stage_order(200, 100));
    }
}

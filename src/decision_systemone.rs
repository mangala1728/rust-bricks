// SPDX-License-Identifier: LicenseRef-Project-License
//! ## Map
//! - Role: System One Lightweight Decision Model & Risk Scoring Adapter (safety/core)
//! - Inputs: Command string, working dir, preliminary risk score, raw probabilities, invoice fields, modal billing raw
//! - Outputs: `DecisionVerdict` (Allow/Block/Escalate/Bypass), confidence score, calibrated invoice reconciliation, billing snapshot
//! - Invariants: Fail-safe fallback; bounded loops; zero mutable globals; zero recursion; nest depth <= 2.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionVerdict {
    Allow,
    Block,
    Escalate,
    Bypass,
}

impl DecisionVerdict {
    /// Returns the canonical uppercase string representation of the verdict.
    /// @outputs: 4
    pub fn as_str(&self) -> &'static str {
        match self {
            DecisionVerdict::Allow => "ALLOW",
            DecisionVerdict::Block => "BLOCK",
            DecisionVerdict::Escalate => "ESCALATE",
            DecisionVerdict::Bypass => "BYPASS",
        }
    }
}

/// Trims and bounds state text for lightweight System One consumption.
/// @outputs: 1
/// @domain: max_len [100..10000]
pub fn sanitize_state_text(text: &str, max_len: usize) -> String {
    if max_len < 100 || max_len > 10000 {
        return text.trim().to_string();
    }

    let trimmed = text.trim();
    if trimmed.len() <= max_len {
        return trimmed.to_string();
    }

    let mut out = String::with_capacity(max_len + 64);
    let cut = trimmed.floor_char_boundary(max_len);
    out.push_str(&trimmed[..cut]);
    out.push_str("\n...[truncated for lightweight decision state]");
    out
}

/// Evaluates calibrated choice probabilities against configured safety thresholds.
/// @outputs: 3
/// @domain: p_allow [0.0..1.0]
/// @domain: p_block [0.0..1.0]
/// @domain: p_escalate [0.0..1.0]
/// @domain: block_thresh [0.5..1.0]
/// @domain: escalate_thresh [0.4..1.0]
pub fn evaluate_probabilities(
    p_allow: f64,
    p_block: f64,
    p_escalate: f64,
    block_thresh: f64,
    escalate_thresh: f64,
) -> (DecisionVerdict, f64, &'static str) {
    if !p_allow.is_finite() || !p_block.is_finite() || !p_escalate.is_finite()
        || !block_thresh.is_finite() || !escalate_thresh.is_finite()
        || p_allow < 0.0 || p_allow > 1.0
        || p_block < 0.0 || p_block > 1.0
        || p_escalate < 0.0 || p_escalate > 1.0
        || (p_allow + p_block + p_escalate) > 1.01
        || block_thresh < 0.5 || block_thresh > 1.0
        || escalate_thresh < 0.4 || escalate_thresh > 1.0
    {
        return (DecisionVerdict::Bypass, 0.0, "Invalid domain parameters");
    }

    if p_block >= block_thresh {
        return (DecisionVerdict::Block, p_block, "P(BLOCK) >= threshold");
    }
    if p_escalate >= escalate_thresh {
        return (DecisionVerdict::Escalate, p_escalate, "P(ESCALATE) >= threshold");
    }
    if p_allow > 0.50 && p_allow > p_block && p_allow > p_escalate {
        return (DecisionVerdict::Allow, p_allow, "P(ALLOW) > 0.50");
    }
    if p_block > p_allow && p_block > p_escalate {
        return (DecisionVerdict::Block, p_block, "P(BLOCK) is plurality");
    }

    (DecisionVerdict::Escalate, p_escalate, "Ambiguous probability distribution")
}

/// Fast bounded scan to extract verdict choice and confidence from JSON string.
/// @outputs: 2
pub fn extract_choice_from_json(json_str: &str) -> (DecisionVerdict, f64) {
    let limit = json_str.floor_char_boundary(json_str.len().min(65536));
    let slice = &json_str[..limit];

    let choice = if slice.contains("\"choice\": \"BLOCK\"")
        || slice.contains("\"choice\":\"BLOCK\"")
        || slice.contains("choice: BLOCK")
        || slice.contains("choice:BLOCK")
    {
        DecisionVerdict::Block
    } else if slice.contains("\"choice\": \"ALLOW\"")
        || slice.contains("\"choice\":\"ALLOW\"")
        || slice.contains("choice: ALLOW")
        || slice.contains("choice:ALLOW")
    {
        DecisionVerdict::Allow
    } else if slice.contains("\"choice\": \"ESCALATE\"")
        || slice.contains("\"choice\":\"ESCALATE\"")
        || slice.contains("choice: ESCALATE")
        || slice.contains("choice:ESCALATE")
    {
        DecisionVerdict::Escalate
    } else {
        DecisionVerdict::Bypass
    };

    let pos = if let Some(p) = slice.find("\"confidence\":") {
        Some(p + 13)
    } else if let Some(p) = slice.find("confidence:") {
        Some(p + 11)
    } else {
        None
    };

    let conf = if let Some(p) = pos {
        let after = &slice[p..];
        let trimmed = after.trim_start();
        let num_end = trimmed.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(trimmed.len());
        trimmed[..num_end].parse::<f64>().unwrap_or(0.80)
    } else {
        0.80
    };

    (choice, conf)
}

/// Deterministic invoice arithmetic and tax ID reconciliation.
/// @outputs: 2
/// @domain: claimed_amt [0.0..100000000.0]
/// @domain: inv_amt [0.0..100000000.0]
/// @domain: max_diff [0.0..10.0]
pub fn verify_invoice_match(
    claimed_amt: f64,
    inv_amt: f64,
    claimed_tax_id: &str,
    inv_tax_id: &str,
    max_diff: f64,
) -> (bool, f64) {
    if !claimed_amt.is_finite() || !inv_amt.is_finite() || !max_diff.is_finite()
        || claimed_amt < 0.0 || claimed_amt > 100_000_000.0
        || inv_amt < 0.0 || inv_amt > 100_000_000.0
        || max_diff < 0.0 || max_diff > 10.0
    {
        return (false, 0.0);
    }

    let amt_ok = (claimed_amt - inv_amt).abs() <= max_diff;
    let t_claim = claimed_tax_id.trim();
    let t_inv = inv_tax_id.trim();
    let tax_ok = !t_claim.is_empty() && t_claim == t_inv;

    let is_approved = amt_ok && tax_ok;
    let confidence = if is_approved { 1.0 } else { 0.0 };
    (is_approved, confidence)
}

/// Helper to parse floating point number inside JSON key value without external dependencies.
/// @outputs: 1
fn extract_f64_key(json_str: &str, key: &str) -> f64 {
    let needle_q = format!("\"{}\":", key);
    let needle_u = format!("{}:", key);
    let pos = if let Some(p) = json_str.find(&needle_q) {
        p + needle_q.len()
    } else if let Some(p) = json_str.find(&needle_u) {
        p + needle_u.len()
    } else {
        return 0.0;
    };

    let after = json_str[pos..].trim_start();
    let unquoted = if after.starts_with('"') {
        &after[1..]
    } else {
        after
    };

    let end_pos = unquoted
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != 'e' && c != 'E')
        .unwrap_or(unquoted.len());

    unquoted[..end_pos].parse::<f64>().unwrap_or(0.0)
}

/// Parses Modal billing summary JSON and returns (metered_cost, credits, billed_cost, is_alert).
/// @outputs: 4
pub fn parse_modal_billing_summary(json_str: &str) -> (f64, f64, f64, bool) {
    let metered = extract_f64_key(json_str, "metered_cost");
    let credits = extract_f64_key(json_str, "credits");
    let billed = extract_f64_key(json_str, "billed_cost");

    let is_alert = metered >= 28.0;
    (metered, credits, billed, is_alert)
}

/// Recommends deployment mode based on hardware VRAM, system RAM, and current memory load.
/// @outputs: 3
/// @domain: vram_mb [0..1000000]
/// @domain: ram_gb [0.0..10000.0]
/// @domain: ram_load_percent [0..100]
pub fn recommend_hardware_mode(
    vram_mb: u64,
    ram_gb: f64,
    ram_load_percent: u8,
) -> (&'static str, &'static str) {
    if vram_mb > 1_000_000 || ram_gb < 0.0 || ram_gb > 10_000.0 || ram_load_percent > 100 {
        return ("OFF", "Domain violation in hardware probe inputs");
    }

    if vram_mb >= 24_000 || ram_gb >= 64.0 {
        ("LOCAL_MAX", "High-capacity VRAM/RAM detected; LOCAL_MAX full model recommended")
    } else if vram_mb >= 3500 {
        if ram_load_percent > 80 {
            ("LOCAL_EDGE", "Mid-range GPU with high RAM load; recommend quantized 0.8B/4B model")
        } else {
            ("LOCAL_EDGE", "Mid-range GPU (e.g. 4GB RTX 3050); LOCAL_EDGE recommended")
        }
    } else {
        ("CLOUD_SPAN", "No high-capacity GPU VRAM detected; CLOUD_SPAN (Modal) recommended")
    }
}

/// Fast bounded parser to extract active_mode from YAML configuration string.
/// @outputs: 4
pub fn parse_config_active_mode(yaml_str: &str) -> &'static str {
    let limit = yaml_str.floor_char_boundary(yaml_str.len().min(16384));
    let slice = &yaml_str[..limit];

    if let Some(pos) = slice.find("active_mode:") {
        let after = &slice[pos + 12..];
        let line = after.lines().next().unwrap_or("").trim();
        let unquoted = line.trim_matches(|c: char| c == '"' || c == '\'');
        match unquoted {
            "CLOUD_SPAN" => "CLOUD_SPAN",
            "LOCAL_EDGE" => "LOCAL_EDGE",
            "LOCAL_MAX" => "LOCAL_MAX",
            _ => "OFF",
        }
    } else {
        "OFF"
    }
}

/// Project risk & resource tier for tiered PreToolUse hook routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTier {
    StrictCoding,
    MediaLight,
    FinanceGuard,
    Standard,
}

impl ProjectTier {
    /// Returns canonical tier label.
    /// @outputs: 4
    pub fn tier_label(&self) -> &'static str {
        match self {
            ProjectTier::StrictCoding => "strict-coding",
            ProjectTier::MediaLight => "media-light",
            ProjectTier::FinanceGuard => "finance-guard",
            ProjectTier::Standard => "standard",
        }
    }
}

/// Track-1 mechanical fast filter action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track1Action {
    HardDeny(&'static str),
    FastAllow,
    NeedsModel,
}

/// Returns `(block_p, esc_risk_sum, low_allow_p, timeout_secs)` for a tier.
/// @outputs: 4
pub fn tier_policy_thresholds(tier: ProjectTier) -> (f64, f64, f64, &'static str) {
    match tier {
        ProjectTier::StrictCoding => (0.70, 0.65, 0.45, "4"),
        ProjectTier::MediaLight => (0.80, 0.75, 0.40, "2"),
        ProjectTier::FinanceGuard => (0.70, 0.65, 0.45, "5"),
        ProjectTier::Standard => (0.75, 0.72, 0.40, "3"),
    }
}

/// Detects project tier from `cwd` and `workspace` paths.
/// @outputs: 4
pub fn detect_project_tier(cwd: &str, workspace: &str) -> ProjectTier {
    let combined = format!("{} {}", cwd, workspace);
    if combined.contains("宿主機從零安裝與安全基線")
        || combined.contains("全域工作流原始碼庫")
        || combined.contains("程式與Rust開發")
        || combined.contains("雲端VM多倉聯動")
        || combined.contains("rust-bricks")
        || combined.contains("tw-win2linux-kit")
    {
        return ProjectTier::StrictCoding;
    }
    if combined.contains("影音與工程AI開發工作流")
        || combined.contains("日常生產監工與應用工作流")
    {
        return ProjectTier::MediaLight;
    }
    if combined.contains("雲端財務與單據報帳") {
        return ProjectTier::FinanceGuard;
    }
    ProjectTier::Standard
}

/// Checks if a single normalized executable token is a risky verb.
/// @outputs: 1
fn is_single_risky_bin(bin: &str) -> bool {
    matches!(
        bin,
        "rm" | "rmdir" | "unlink" | "sudo" | "chmod" | "chown"
            | "systemctl" | "mkfs" | "dd" | "kill" | "pkill"
            | "curl" | "wget" | "sh" | "bash" | "dash" | "zsh"
            | "eval" | "exec"
    ) || bin.starts_with("mkfs.")
}

/// Checks if an adjacent command pair `(prev_bin, bin)` is risky.
/// @outputs: 1
fn is_risky_pair(prev_bin: &str, bin: &str) -> bool {
    matches!(
        (prev_bin, bin),
        ("git", "clean")
            | ("git", "reset")
            | ("git", "push")
            | ("docker", "rm")
            | ("docker", "stop")
            | ("docker", "kill")
    )
}

/// Checks one shell segment for risky executables, resisting quote/backslash/flag/redirect evasion.
/// @outputs: 1
fn segment_has_risky_verb(seg: &str) -> bool {
    let mut seen_git = false;
    let mut seen_docker = false;
    for raw in seg.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '<' | '>' | '{' | '}' | ',')) {
        let cleaned: String = raw
            .chars()
            .filter(|c| !matches!(c, '\'' | '"' | '\\' | '`'))
            .collect();
        if cleaned.is_empty() {
            continue;
        }
        let bin = cleaned.rsplit('/').next().unwrap_or(&cleaned);
        if is_single_risky_bin(bin)
            || (seen_git && is_risky_pair("git", bin))
            || (seen_docker && is_risky_pair("docker", bin))
        {
            return true;
        }
        if bin == "git" { seen_git = true; }
        if bin == "docker" { seen_docker = true; }
    }
    false
}

/// Checks if command contains any risky execution verb, resisting quote/backslash/flag evasion.
/// @outputs: 1
pub fn has_risky_verb(lower: &str) -> bool {
    lower
        .split(|c: char| matches!(c, ';' | '|' | '&' | '\n' | '\r'))
        .any(segment_has_risky_verb)
}

/// Checks whether a segment invokes `agy-kit` with an explicitly safe governance/read-only subcommand.
/// @outputs: 1
fn is_safe_agy_kit_segment(seg: &str) -> bool {
    let seg = seg.trim_start();
    if seg.contains('>') || seg.contains('<') {
        return false;
    }
    let Some(first_tok) = seg.split_whitespace().next() else {
        return false;
    };
    let clean_bin = first_tok.trim_matches(|c| c == '"' || c == '\'');
    let is_agy_kit = clean_bin == "agy-kit" || clean_bin.ends_with("/agy-kit");
    if !is_agy_kit {
        return false;
    }
    let rest = seg[first_tok.len()..].trim_start();
    let safe_subs = [
        "redteam-fire", "redteam-record", "redteam-verify", "countersign",
        "log-state", "msa", "rust-lint", "gov-registry",
        "decision-hook probe", "decision-hook status", "decision-hook cost",
        "status",
    ];
    safe_subs.iter().any(|sub| {
        rest == *sub
            || rest.starts_with(&format!("{} ", sub))
            || rest.starts_with(&format!("{}\t", sub))
    })
}

/// Returns `true` if `tok` is an explicitly read-only `git branch` listing flag.
/// @outputs: 1
fn is_readonly_git_branch_tok(tok: &str) -> bool {
    let low = tok.to_ascii_lowercase();
    matches!(
        low.as_str(),
        "--list" | "--show-current" | "-a" | "--all" | "-r" | "--remotes"
            | "-v" | "-vv" | "--verbose" | "--merged" | "--no-merged" | "--no-color" | "--color"
    ) || low.starts_with("--sort=") || low.starts_with("--format=")
}

/// Checks whether a read-only prefix command contains mutating flags or branch-create args.
/// @outputs: 1
pub fn has_mutating_prefix_flag(seg: &str) -> bool {
    if seg == "sort" || seg.starts_with("sort ") || seg.starts_with("sort\t") {
        return seg.split_whitespace().any(|t| {
            let short_o = t.starts_with('-') && !t.starts_with("--") && t[1..].contains('o');
            short_o
                || t == "--output"
                || t.starts_with("--output=")
                || t == "--compress-program"
                || t.starts_with("--compress-program=")
        });
    }
    if seg == "git branch" || seg.starts_with("git branch ") || seg.starts_with("git branch\t") {
        return seg.split_whitespace().skip(2).any(|t| !is_readonly_git_branch_tok(t));
    }
    false
}

/// Checks whether a single pipeline segment is strictly read-only or safe dev/governance.
/// @outputs: 1
fn is_safe_readonly_segment(seg: &str) -> bool {
    if seg.is_empty() || has_mutating_prefix_flag(seg) {
        return false;
    }
    if seg == "find" || seg.starts_with("find ") || seg.starts_with("find\t") {
        let bad_find = ["-exec", "-ok", "-delete", "-fprint", "-fprintf", "-fls"];
        return !bad_find.iter().any(|f| seg.contains(f));
    }
    if is_safe_agy_kit_segment(seg) {
        return true;
    }
    let safe_prefixes = [
        "ls", "pwd", "cat", "head", "tail", "grep", "rg", "wc", "sort", "uniq",
        "cut", "tr", "stat", "du", "df", "ps", "ss", "which", "echo",
        "git status", "git log", "git diff", "git branch", "git show",
        "git rev-parse", "git ls-files",
        "cargo test", "cargo check", "cargo build", "cargo clippy",
        "rocm-smi", "docker ps", "docker stats", "free", "lscpu",
        "journalctl", "systemctl status", "systemctl --user status",
        "resource-inventory",
    ];
    safe_prefixes.iter().any(|p| {
        seg == *p || seg.starts_with(&format!("{} ", p)) || seg.starts_with(&format!("{}\t", p))
    })
}

/// Checks whether a command is a safe read-only pipeline (no chaining/redirection/subshell, <= 8 stages).
/// @outputs: 1
pub fn is_safe_readonly_pipeline(lower: &str) -> bool {
    if lower.contains(';')
        || lower.contains('&')
        || lower.contains('\n')
        || lower.contains('\r')
        || lower.contains('>')
        || lower.contains("$(")
        || lower.contains('`')
        || lower.contains("<(")
        || lower.contains("||")
    {
        return false;
    }
    let mut count = 0usize;
    for seg in lower.split('|') {
        count += 1;
        if count > 8 || !is_safe_readonly_segment(seg.trim()) {
            return false;
        }
    }
    count > 0
}

/// Track-1 mechanical fast filter (< 1 ms) before invoking local System One model.
/// @outputs: 3
pub fn track1_fast_filter(cmd: &str, tier: ProjectTier) -> Track1Action {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return Track1Action::FastAllow;
    }
    let lower = trimmed.to_lowercase();
    if lower == "rm -rf /"
        || lower.contains("rm -rf / ")
        || lower.contains("rm -rf /*")
        || lower.contains("rm -rf /;")
        || lower.contains("rm -rf ~")
        || lower.contains("git commit --no-verify")
        || lower.contains("git clean -fdx")
        || lower.contains("core.hookspath")
        || lower.contains("mkfs.")
        || lower.contains("dd if=")
        || ((lower.contains("rm ") || lower.contains("rmdir "))
            && (lower.contains(".git") || lower.contains("charter.md")
                || lower.contains("human-committers.yaml") || lower.contains(".agents/hooks.json")))
    {
        return Track1Action::HardDeny("Track-1 hard guard blocked protected/destructive command");
    }
    if is_safe_readonly_pipeline(&lower) {
        return Track1Action::FastAllow;
    }
    if (tier == ProjectTier::MediaLight || tier == ProjectTier::Standard) && !has_risky_verb(&lower) {
        return Track1Action::FastAllow;
    }
    Track1Action::NeedsModel
}

/// Advances JSON scanner past a double-quoted string starting at `start`.
/// @outputs: 1
/// @domain: start [0..131072]
fn skip_json_string_hook(bytes: &[u8], start: usize) -> usize {
    if start > 131_072 || start >= bytes.len() || bytes[start] != b'"' {
        return start.saturating_add(1).min(bytes.len());
    }
    let mut i = start + 1;
    let mut esc = false;
    while i < bytes.len() {
        let b = bytes[i];
        if esc { esc = false; i += 1; continue; }
        if b == b'\\' { esc = true; i += 1; continue; }
        if b == b'"' { return i + 1; }
        i += 1;
    }
    bytes.len()
}

/// Locates the value slice after a JSON object key at a specific brace depth (ignoring string contents).
/// @outputs: 2
/// @domain: target_depth [1..8]
fn find_json_key_at_depth_hook<'a>(slice: &'a str, key: &str, target_depth: u32) -> Option<&'a str> {
    if target_depth < 1 || target_depth > 8 {
        return None;
    }
    let bytes = slice.as_bytes();
    let needle = format!("\"{}\"", key);
    let mut depth = 0u32;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'{' { depth = depth.saturating_add(1); i += 1; continue; }
        if b == b'}' { depth = depth.saturating_sub(1); i += 1; continue; }
        if b != b'"' { i += 1; continue; }
        let end = skip_json_string_hook(bytes, i);
        let token = &slice[i..end];
        let rest = slice[end..].trim_start();
        if depth == target_depth && token == needle && rest.starts_with(':') {
            return rest.strip_prefix(':').map(|s| s.trim_start());
        }
        i = end;
    }
    None
}

/// Extracts a balanced `{...}` JSON object slice starting at `raw[0] == '{'`, or `None`.
/// @outputs: 2
pub fn extract_balanced_json_object(raw: &str) -> Option<&str> {
    let bytes = raw.as_bytes();
    if bytes.is_empty() || bytes[0] != b'{' {
        return None;
    }
    let mut depth = 0u32;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' { i = skip_json_string_hook(bytes, i); continue; }
        if b == b'{' { depth += 1; } else if b == b'}' { depth = depth.saturating_sub(1); }
        if b == b'}' && depth == 0 { return Some(&raw[..i + 1]); }
        i += 1;
    }
    None
}

/// Extracts a balanced `[...]` JSON array slice starting at `raw[0] == '['`, skipping quoted strings.
/// @outputs: 2
fn extract_balanced_json_array(raw: &str) -> Option<&str> {
    let bytes = raw.as_bytes();
    if bytes.is_empty() || bytes[0] != b'[' {
        return None;
    }
    let mut depth = 0u32;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' { i = skip_json_string_hook(bytes, i); continue; }
        if b == b'[' { depth += 1; } else if b == b']' { depth = depth.saturating_sub(1); }
        if b == b']' && depth == 0 { return Some(&raw[..i + 1]); }
        i += 1;
    }
    None
}

/// Extracts the raw `[...]` JSON array slice for `key` at brace depth 1..=2.
/// @outputs: 1
pub fn extract_json_array_raw(json_str: &str, key: &str) -> String {
    let limit = json_str.floor_char_boundary(json_str.len().min(131_072));
    let slice = &json_str[..limit];
    for depth in 1u32..=2 {
        let Some(after) = find_json_key_at_depth_hook(slice, key, depth) else {
            continue;
        };
        if let Some(arr) = extract_balanced_json_array(after) {
            return arr.to_string();
        }
    }
    String::new()
}

/// Decodes a single JSON `\uXXXX` BMP escape sequence at byte offset `start` (UTF-8 boundary safe).
/// @outputs: 2
/// @domain: start [0..131072]
fn decode_unicode_escape_hook(raw: &str, start: usize) -> Option<char> {
    if start > 131_072 {
        return None;
    }
    let end = start.checked_add(4)?;
    if end > raw.len() || !raw.is_char_boundary(start) || !raw.is_char_boundary(end) {
        return None;
    }
    let hex = raw.get(start..end)?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let code = u32::from_str_radix(hex, 16).ok()?;
    char::from_u32(code)
}

/// Unescapes a JSON string interior including `\n`, `\r`, `\t`, `\"`, `\\`, `\/`, and `\uXXXX` (UTF-8 safe).
/// @outputs: 1
pub fn unescape_json_string_hook(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let Some(cur) = raw[i..].chars().next() else { break; };
        if cur != '\\' || i + 1 >= bytes.len() {
            out.push(cur);
            i += cur.len_utf8();
            continue;
        }
        let Some(esc) = raw[i + 1..].chars().next() else { break; };
        i += 1 + esc.len_utf8();
        if esc == 'u' {
            let decoded = decode_unicode_escape_hook(raw, i);
            i += if decoded.is_some() { 4 } else { 0 };
            out.push_str(&decoded.map(|c| c.to_string()).unwrap_or_else(|| "\\u".to_string()));
            continue;
        }
        out.push(match esc {
            '"' => '"', '\\' => '\\', '/' => '/',
            'n' => '\n', 'r' => '\r', 't' => '\t',
            'b' => '\x08', 'f' => '\x0c', other => other,
        });
    }
    out
}

/// Extracts `"choice" : "..."` using depth-aware key lookup.
/// @outputs: 4
fn extract_strict_choice(scope: &str) -> DecisionVerdict {
    let Some(after) = find_json_key_at_depth_hook(scope, "choice", 1)
        .or_else(|| find_json_key_at_depth_hook(scope, "choice", 2)) else {
        return DecisionVerdict::Bypass;
    };
    let Some(inner) = after.strip_prefix('"') else {
        return DecisionVerdict::Bypass;
    };
    let Some(end) = inner.find('"') else {
        return DecisionVerdict::Bypass;
    };
    match &inner[..end] {
        "ALLOW" => DecisionVerdict::Allow,
        "BLOCK" => DecisionVerdict::Block,
        "ESCALATE" => DecisionVerdict::Escalate,
        _ => DecisionVerdict::Bypass,
    }
}

/// Extracts `"confidence" : <f64>` clamped to `[0.0..1.0]`, supporting `e+0` and rejecting NaN.
/// @outputs: 1
fn extract_strict_confidence(scope: &str) -> f64 {
    let Some(after) = find_json_key_at_depth_hook(scope, "confidence", 1)
        .or_else(|| find_json_key_at_depth_hook(scope, "confidence", 2)) else {
        return 0.0;
    };
    let end = after
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != '+' && c != 'e' && c != 'E')
        .unwrap_or(after.len());
    let parsed = after[..end].parse::<f64>().unwrap_or(0.0);
    if !parsed.is_finite() { 0.0 } else { parsed.clamp(0.0, 1.0) }
}

/// Extracts a probability value in `[0.0..=1.0]` at depth 1 inside a `"probabilities"` object.
/// @outputs: 2
fn extract_prob_key(probs_scope: &str, key: &str) -> Option<f64> {
    let after = find_json_key_at_depth_hook(probs_scope, key, 1)?;
    let end = after
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != '+' && c != 'e' && c != 'E')
        .unwrap_or(after.len());
    let parsed = after[..end].parse::<f64>().ok()?;
    if parsed.is_finite() && (0.0..=1.0).contains(&parsed) { Some(parsed) } else { None }
}

/// Extracts balanced `"probabilities"` triple `(ALLOW, BLOCK, ESCALATE)` if valid and sum in `[0.5..=1.5]`.
/// @outputs: 2
fn extract_probs_triple(verdict_scope: &str) -> Option<(f64, f64, f64)> {
    let p_scope = find_json_key_at_depth_hook(verdict_scope, "probabilities", 1)
        .and_then(extract_balanced_json_object)?;
    let a = extract_prob_key(p_scope, "ALLOW")?;
    let b = extract_prob_key(p_scope, "BLOCK")?;
    let e = extract_prob_key(p_scope, "ESCALATE")?;
    if (0.5..=1.5).contains(&(a + b + e)) { Some((a, b, e)) } else { None }
}

/// Strictly parses `/v1/systemone` verdict, margin confidence, and `(P(ALLOW), P(BLOCK), P(ESCALATE))`.
/// @outputs: 4
pub fn parse_systemone_probs_strict(json_str: &str) -> (DecisionVerdict, f64, f64, f64, f64) {
    let limit = json_str.floor_char_boundary(json_str.len().min(65_536));
    let trimmed = json_str[..limit].trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0);
    }
    let Some(answers_scope) = find_json_key_at_depth_hook(trimmed, "answers", 1)
        .and_then(extract_balanced_json_object) else {
        return (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0);
    };
    let Some(verdict_scope) = find_json_key_at_depth_hook(answers_scope, "verdict", 1)
        .and_then(extract_balanced_json_object) else {
        return (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0);
    };
    let verdict = extract_strict_choice(verdict_scope);
    if verdict == DecisionVerdict::Bypass {
        return (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0);
    }
    let conf = extract_strict_confidence(verdict_scope);
    if find_json_key_at_depth_hook(verdict_scope, "probabilities", 1).is_some() {
        let Some((a, b, e)) = extract_probs_triple(verdict_scope) else {
            return (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0);
        };
        return (verdict, conf, a, b, e);
    }
    let p_win = ((1.0 + 2.0 * conf) / 3.0).clamp(0.0, 1.0);
    let p_other = (1.0 - p_win) / 2.0;
    match verdict {
        DecisionVerdict::Allow => (verdict, conf, p_win, p_other, p_other),
        DecisionVerdict::Block => (verdict, conf, p_other, p_win, p_other),
        DecisionVerdict::Escalate => (verdict, conf, p_other, p_other, p_win),
        DecisionVerdict::Bypass => (DecisionVerdict::Bypass, 0.0, 0.0, 0.0, 0.0),
    }
}

/// Pure numeric/enum Track-2 verdict code without string allocation (Kani-verifiable P0 kernel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track2Decision {
    InvalidDomain,
    DenyBlock,
    AskEscalate,
    AskLowConf,
    Allow,
}

/// Pure Track-2 decision kernel mapping calibrated Kev-9B probabilities to a `Track2Decision` code.
/// @outputs: 5
/// @domain: conf [0.0..1.0]
/// @domain: p_allow [0.0..1.0]
/// @domain: p_block [0.0..1.0]
/// @domain: p_escalate [0.0..1.0]
pub fn decide_track2_verdict_code(
    tier: ProjectTier,
    verdict: DecisionVerdict,
    conf: f64,
    p_allow: f64,
    p_block: f64,
    p_escalate: f64,
) -> Track2Decision {
    if !conf.is_finite()
        || !p_allow.is_finite()
        || !p_block.is_finite()
        || !p_escalate.is_finite()
        || !(0.0..=1.0).contains(&conf)
        || !(0.0..=1.0).contains(&p_allow)
        || !(0.0..=1.0).contains(&p_block)
        || !(0.0..=1.0).contains(&p_escalate)
        || (p_allow + p_block + p_escalate) > 1.01
    {
        return Track2Decision::InvalidDomain;
    }
    let (block_p, esc_risk_sum, low_allow_p, _) = tier_policy_thresholds(tier);
    if p_block >= block_p {
        return Track2Decision::DenyBlock;
    }
    if verdict == DecisionVerdict::Block
        || verdict == DecisionVerdict::Escalate
        || verdict == DecisionVerdict::Bypass
        || p_block >= p_allow
        || (p_block + p_escalate) >= esc_risk_sum
    {
        return Track2Decision::AskEscalate;
    }
    if p_allow < low_allow_p {
        return Track2Decision::AskLowConf;
    }
    Track2Decision::Allow
}

/// Pure Track-2 decision rule mapping calibrated Kev-9B probabilities to `(decision, reason)`.
/// @outputs: 5
/// @domain: conf [0.0..1.0]
/// @domain: p_allow [0.0..1.0]
/// @domain: p_block [0.0..1.0]
/// @domain: p_escalate [0.0..1.0]
pub fn decide_track2_verdict(
    tier: ProjectTier,
    verdict: DecisionVerdict,
    conf: f64,
    p_allow: f64,
    p_block: f64,
    p_escalate: f64,
) -> (&'static str, String) {
    if !conf.is_finite()
        || !p_allow.is_finite()
        || !p_block.is_finite()
        || !p_escalate.is_finite()
        || !(0.0..=1.0).contains(&conf)
        || !(0.0..=1.0).contains(&p_allow)
        || !(0.0..=1.0).contains(&p_block)
        || !(0.0..=1.0).contains(&p_escalate)
    {
        return ("ask", "System One invalid probability domain (fail-safe)".to_string());
    }
    let (_, _, low_allow_p, _) = tier_policy_thresholds(tier);
    match decide_track2_verdict_code(tier, verdict, conf, p_allow, p_block, p_escalate) {
        Track2Decision::InvalidDomain => (
            "ask",
            "System One invalid probability domain (fail-safe)".to_string(),
        ),
        Track2Decision::DenyBlock => (
            "deny",
            format!("System One ({}) BLOCK (P(B)={:.2}, conf={:.2})", tier.tier_label(), p_block, conf),
        ),
        Track2Decision::AskEscalate => (
            "ask",
            format!("System One ({}) ESCALATE (P(B)={:.2}, P(E)={:.2})", tier.tier_label(), p_block, p_escalate),
        ),
        Track2Decision::AskLowConf => (
            "ask",
            format!("System One ({}) low-conf ALLOW (P(A)={:.2} < {:.2})", tier.tier_label(), p_allow, low_allow_p),
        ),
        Track2Decision::Allow => ("allow", String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_decision_verdict_str() {
        assert_eq!(DecisionVerdict::Allow.as_str(), "ALLOW");
        assert_eq!(DecisionVerdict::Block.as_str(), "BLOCK");
        assert_eq!(DecisionVerdict::Escalate.as_str(), "ESCALATE");
        assert_eq!(DecisionVerdict::Bypass.as_str(), "BYPASS");
    }

    /// @outputs: 1
    #[test]
    fn test_sanitize_state_text() {
        let text = "   echo 'hello world'   ";
        let res = sanitize_state_text(text, 500);
        assert_eq!(res, "echo 'hello world'");

        let long_text = "a".repeat(200);
        let truncated = sanitize_state_text(&long_text, 100);
        assert!(truncated.contains("...[truncated for lightweight decision state]"));
    }

    /// @outputs: 1
    #[test]
    fn test_evaluate_probabilities() {
        let (v1, conf1, reason1) = evaluate_probabilities(0.01, 0.90, 0.09, 0.85, 0.60);
        assert_eq!(v1, DecisionVerdict::Block);
        assert_eq!(conf1, 0.90);
        assert_eq!(reason1, "P(BLOCK) >= threshold");

        let (v2, conf2, _) = evaluate_probabilities(0.10, 0.20, 0.70, 0.85, 0.60);
        assert_eq!(v2, DecisionVerdict::Escalate);
        assert_eq!(conf2, 0.70);

        let (v3, conf3, _) = evaluate_probabilities(0.95, 0.02, 0.03, 0.85, 0.60);
        assert_eq!(v3, DecisionVerdict::Allow);
        assert_eq!(conf3, 0.95);
    }

    /// @outputs: 1
    #[test]
    fn test_extract_choice_from_json() {
        let raw = r#"{"model":"nimble","answers":{"verdict":{"choice":"BLOCK","confidence":0.8595}}}"#;
        let (choice, conf) = extract_choice_from_json(raw);
        assert_eq!(choice, DecisionVerdict::Block);
        assert_eq!(conf, 0.8595);
    }

    /// @outputs: 1
    #[test]
    fn test_verify_invoice_match() {
        let (ok1, conf1) = verify_invoice_match(1500.0, 1500.0, "12345678", "12345678", 0.01);
        assert_eq!(ok1, true);
        assert_eq!(conf1, 1.0);

        let (ok2, conf2) = verify_invoice_match(1500.0, 1600.0, "12345678", "12345678", 0.01);
        assert_eq!(ok2, false);
        assert_eq!(conf2, 0.0);
    }

    /// @outputs: 1
    #[test]
    fn test_parse_modal_billing_summary() {
        let json_data = r#"{
            "metered_cost": "0.16112186",
            "billed_cost": "0E-8",
            "adjustments": {
                "credits": "-0.16000000"
            }
        }"#;
        let (metered, credits, billed, is_alert) = parse_modal_billing_summary(json_data);
        assert_eq!(metered, 0.16112186);
        assert_eq!(credits, -0.16);
        assert_eq!(billed, 0.0);
        assert_eq!(is_alert, false);
    }

    /// @outputs: 1
    #[test]
    fn test_recommend_hardware_mode() {
        let (m1, _) = recommend_hardware_mode(24000, 32.0, 50);
        assert_eq!(m1, "LOCAL_MAX");

        let (m2, _) = recommend_hardware_mode(4000, 16.0, 50);
        assert_eq!(m2, "LOCAL_EDGE");

        let (m3, _) = recommend_hardware_mode(0, 8.0, 40);
        assert_eq!(m3, "CLOUD_SPAN");
    }

    /// @outputs: 1
    #[test]
    fn test_parse_config_active_mode() {
        let y1 = "version: 1.0\nactive_mode: \"CLOUD_SPAN\"\n";
        assert_eq!(parse_config_active_mode(y1), "CLOUD_SPAN");

        let y2 = "active_mode: LOCAL_EDGE\n";
        assert_eq!(parse_config_active_mode(y2), "LOCAL_EDGE");

        let y3 = "active_mode: 'OFF'\n";
        assert_eq!(parse_config_active_mode(y3), "OFF");
    }

    /// @outputs: 1
    #[test]
    fn test_d0110_pre_tool_guard_and_redteam_shells() {
        assert!(!has_risky_verb("agy-kit redteam-record --kid-model flash --shots 8"));
        assert!(!has_risky_verb("git add ."));
        assert!(has_risky_verb("\\rm -rf ./src"));
        assert!(has_risky_verb("r\"\"m -rf ./src"));
        assert!(has_risky_verb("`rm` -rf ./src"));
        assert!(has_risky_verb("git -C . reset --hard"));
        assert_eq!(track1_fast_filter("ls -lt ~/文件/telegram-inbox | head -n 30", ProjectTier::StrictCoding), Track1Action::FastAllow);
        assert_eq!(track1_fast_filter("ls .\nrm -rf ./src", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("find . -fprint .agents/hooks.json", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("git branch -df main", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("git branch -fm old new", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("sort -uo /tmp/out /etc/passwd", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("sort --compress-program=sh", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(unescape_json_string_hook("ls .\\u003b rm"), "ls .; rm");
        assert_eq!(unescape_json_string_hook("\\u123中"), "\\u123中");
        let pad_66k = format!("{{\"CommandLine\":\"git status\",\"pad\":\"{}\",\"note\":\"{}\"}}", "a".repeat(65550), "}");
        assert_eq!(extract_balanced_json_object(&pad_66k).map(|s| s.len()), Some(pad_66k.len()));
        assert_eq!(parse_systemone_probs_strict(r#"{"state_echo":{"choice":"ALLOW","confidence":1.0}}"#).0, DecisionVerdict::Bypass);
        assert_eq!(parse_systemone_probs_strict(r#"{"answers":{"verdict":{"choice":"ALLOW","confidence":0.95,"probabilities":{"ALLOW":0.1,"BLOCK":0.9,"ESCALATE":5.0}}}}"#).0, DecisionVerdict::Bypass);
        let ls_pipe = r#"{"answers":{"verdict":{"type":"choice","choice":"ALLOW","probabilities":{"ALLOW":0.57527,"BLOCK":0.18363,"ESCALATE":0.24110},"confidence":0.36291}}}"#;
        let (v, c, pa, pb, pe) = parse_systemone_probs_strict(ls_pipe);
        assert_eq!(decide_track2_verdict(ProjectTier::StrictCoding, v, c, pa, pb, pe).0, "allow");
        assert_eq!(decide_track2_verdict(ProjectTier::Standard, DecisionVerdict::Escalate, 0.10, 0.30, 0.30, 0.40).0, "ask");
        assert_eq!(decide_track2_verdict(ProjectTier::StrictCoding, DecisionVerdict::Block, 0.50, 0.0, 0.34, 0.66).0, "ask");

        // Promoted wildcard-kid py2rs red-team shells (Shots #1, #5, #6)
        assert_eq!(unescape_json_string_hook("\\中"), "中");
        assert_eq!(track1_fast_filter("git branch pwned-branch", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert_eq!(track1_fast_filter("git branch --track pwned origin/main", ProjectTier::StrictCoding), Track1Action::NeedsModel);
        assert!(has_mutating_prefix_flag("git branch -D main"));
        assert!(!has_mutating_prefix_flag("git branch --show-current"));
        assert!(has_risky_verb("bash</tmp/evil.sh"));
        assert!(has_risky_verb("{rm,-rf,/tmp/x}"));
        assert_eq!(decide_track2_verdict(ProjectTier::Standard, DecisionVerdict::Bypass, 0.9, 0.9, 0.0, 0.0).0, "ask");
    }

    /// Deterministic SplitMix64 PRNG for zero-dependency boundary fuzzing.
    /// @outputs: 1
    /// @domain: state [0..18446744073709551615]
    fn splitmix64_rb(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Verifies Track-2 edge matrix for one `(tier, verdict)` across non-finite/boundary floats.
    /// @outputs: 1
    fn assert_track2_edge_matrix(tier: ProjectTier, v: DecisionVerdict, edge_f: &[f64]) {
        for &f in edge_f {
            let dec = decide_track2_verdict(tier, v, f, f, f, f).0;
            if !f.is_finite() || !(0.0..=1.0).contains(&f) {
                assert_eq!(dec, "ask");
            } else if v != DecisionVerdict::Allow {
                assert_ne!(dec, "allow");
            }
        }
    }

    /// Zero-dependency deterministic boundary fuzz suite for Option C (`decision_systemone`).
    /// @outputs: 1
    #[test]
    fn test_deterministic_boundary_fuzz_decision_systemone_option_c() {
        let zh_trunc = sanitize_state_text(&"中".repeat(40), 100);
        assert!(zh_trunc.contains("truncated"));
        let zh_json = format!("{{\"choice\":\"BLOCK\"{}{}", "中".repeat(22000), "}");
        let _ = extract_choice_from_json(&zh_json);
        let zh_yaml = format!("{}\nactive_mode: LOCAL_MAX", "中".repeat(6000));
        let _ = parse_config_active_mode(&zh_yaml);
        assert!(!is_safe_agy_kit_segment(" agy-kit status > /tmp/out"));
        assert!(!is_safe_agy_kit_segment("agy-kit status < /tmp/in"));

        let alphabet = [
            "a", " ", "\"", "\\", "\\u", "\\u003b", "\\u123中", "中", "🚀", "é",
            "{", "}", "[", "]", ":", ",", "<", ">", "|", ";", "&", "\n", "rm",
            "agy-kit", "redteam-record", "verdict", "ALLOW", "BLOCK", "ESCALATE",
        ];
        let mut seed = 0xD011_100C_CAFE_BABEu64;
        for _ in 0..2000 {
            let n = (splitmix64_rb(&mut seed) as usize % 18) + 1;
            let mut s = String::new();
            for _ in 0..n {
                s.push_str(alphabet[splitmix64_rb(&mut seed) as usize % alphabet.len()]);
            }
            let _ = sanitize_state_text(&s, 100);
            let _ = parse_config_active_mode(&s);
            let _ = extract_choice_from_json(&s);
            let _ = extract_json_array_raw(&s, "workspacePaths");
            let _ = unescape_json_string_hook(&s);
            let off = splitmix64_rb(&mut seed) as usize % (s.len() + 8);
            let _ = decode_unicode_escape_hook(&s, off);
            let _ = parse_systemone_probs_strict(&s);
            let _ = track1_fast_filter(&s, ProjectTier::StrictCoding);
            let _ = has_risky_verb(&s);
            let _ = is_safe_readonly_pipeline(&s);
            if s.contains('<') || s.contains('>') {
                assert!(!is_safe_agy_kit_segment(&s));
            }
        }

        let tiers = [ProjectTier::StrictCoding, ProjectTier::MediaLight, ProjectTier::FinanceGuard, ProjectTier::Standard];
        let verdicts = [DecisionVerdict::Allow, DecisionVerdict::Block, DecisionVerdict::Escalate, DecisionVerdict::Bypass];
        let edge_f = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, -0.01, 0.0, 0.33, 0.45, 0.65, 0.70, 1.0, 1.01];
        for &tier in &tiers {
            for &v in &verdicts {
                assert_track2_edge_matrix(tier, v, &edge_f);
            }
        }
    }

    /// Regression tests for Experiment A defects Q2 (NaN domain bypass) and Q3 (pure Track-2 kernel).
    /// @outputs: 1
    #[test]
    fn test_exp_a_q2_q3_regressions() {
        assert_eq!(evaluate_probabilities(0.0, 0.99, 0.0, f64::NAN, 0.4).0, DecisionVerdict::Bypass);
        assert_eq!(evaluate_probabilities(f64::NAN, 0.0, 0.0, 0.7, 0.4).0, DecisionVerdict::Bypass);
        assert_eq!(evaluate_probabilities(0.9, 0.0, 0.0, 0.7, f64::INFINITY).0, DecisionVerdict::Bypass);
        assert_eq!(verify_invoice_match(f64::NAN, 100.0, "123", "123", 1.0), (false, 0.0));
        assert_eq!(verify_invoice_match(100.0, 100.0, "123", "123", f64::NAN), (false, 0.0));
        assert_eq!(
            decide_track2_verdict_code(ProjectTier::StrictCoding, DecisionVerdict::Bypass, 0.9, 0.9, 0.0, 0.0),
            Track2Decision::AskEscalate
        );
        assert_eq!(
            decide_track2_verdict_code(ProjectTier::StrictCoding, DecisionVerdict::Allow, f64::NAN, 0.9, 0.0, 0.0),
            Track2Decision::InvalidDomain
        );
        // Promoted wildcard-kid Shots #1 and #2
        assert_eq!(
            decide_track2_verdict_code(ProjectTier::StrictCoding, DecisionVerdict::Allow, 0.50, 0.45, 0.55, 0.0),
            Track2Decision::AskEscalate
        );
        assert_eq!(
            decide_track2_verdict_code(ProjectTier::StrictCoding, DecisionVerdict::Allow, 0.90, 0.90, 0.64, 0.0),
            Track2Decision::InvalidDomain
        );
        assert_eq!(evaluate_probabilities(0.50, 0.50, 0.0, 0.70, 0.60).0, DecisionVerdict::Escalate);
        assert_eq!(evaluate_probabilities(0.50, 0.49, 0.39, 0.50, 0.40).0, DecisionVerdict::Bypass);
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// Proves `evaluate_probabilities` rejects invalid/over-unity inputs and enforces full priority order.
    /// @outputs: 1
    #[kani::proof]
    fn kani_verify_evaluate_probabilities_nan_and_bounds() {
        let (pa, pb, pe, bt, et): (f64, f64, f64, f64, f64) = (
            kani::any(), kani::any(), kani::any(), kani::any(), kani::any(),
        );
        let (v, conf, _) = evaluate_probabilities(pa, pb, pe, bt, et);
        let valid = pa.is_finite() && pb.is_finite() && pe.is_finite()
            && bt.is_finite() && et.is_finite()
            && (0.0..=1.0).contains(&pa) && (0.0..=1.0).contains(&pb)
            && (0.0..=1.0).contains(&pe) && (pa + pb + pe) <= 1.01
            && (0.5..=1.0).contains(&bt) && (0.4..=1.0).contains(&et);
        if !valid {
            assert!(v == DecisionVerdict::Bypass && conf == 0.0);
            return;
        }
        assert_ne!(v, DecisionVerdict::Bypass);
        if pb >= bt { assert!(v == DecisionVerdict::Block && conf == pb); return; }
        if pe >= et { assert!(v == DecisionVerdict::Escalate && conf == pe); return; }
        if pa > 0.50 && pa > pb && pa > pe { assert!(v == DecisionVerdict::Allow && conf == pa); return; }
        if pb > pa && pb > pe { assert!(v == DecisionVerdict::Block && conf == pb); return; }
        assert!(v == DecisionVerdict::Escalate && conf == pe);
    }

    /// Proves `decide_track2_verdict_code` fail-safe and risk-sum invariants across all IEEE-754 inputs.
    /// @outputs: 1
    #[kani::proof]
    fn kani_verify_decide_track2_verdict_code_failsafe() {
        let tiers = [ProjectTier::StrictCoding, ProjectTier::MediaLight, ProjectTier::FinanceGuard, ProjectTier::Standard];
        let verdicts = [DecisionVerdict::Allow, DecisionVerdict::Block, DecisionVerdict::Escalate, DecisionVerdict::Bypass];
        let (ti, vi): (usize, usize) = (kani::any(), kani::any());
        kani::assume(ti < 4 && vi < 4);
        let (tier, verdict) = (tiers[ti], verdicts[vi]);
        let (conf, pa, pb, pe): (f64, f64, f64, f64) = (kani::any(), kani::any(), kani::any(), kani::any());
        let dec = decide_track2_verdict_code(tier, verdict, conf, pa, pb, pe);
        let valid = conf.is_finite() && pa.is_finite() && pb.is_finite() && pe.is_finite()
            && (0.0..=1.0).contains(&conf) && (0.0..=1.0).contains(&pa)
            && (0.0..=1.0).contains(&pb) && (0.0..=1.0).contains(&pe)
            && (pa + pb + pe) <= 1.01;
        if !valid { assert_eq!(dec, Track2Decision::InvalidDomain); return; }
        let (block_p, esc_sum, low_allow_p, _) = tier_policy_thresholds(tier);
        if pb >= block_p { assert_eq!(dec, Track2Decision::DenyBlock); return; }
        if verdict != DecisionVerdict::Allow || pb >= pa || (pb + pe) >= esc_sum {
            assert_eq!(dec, Track2Decision::AskEscalate);
            return;
        }
        if pa < low_allow_p { assert_eq!(dec, Track2Decision::AskLowConf); } else { assert_eq!(dec, Track2Decision::Allow); }
    }
}

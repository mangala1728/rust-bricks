// SPDX-License-Identifier: MIT OR Apache-2.0
// ## Map
// - Role: core/sys_bin_dispatch — Pure-std cross-platform Rust binary candidate builder & dispatch target selector
// - Inputs: Repository root path, binary name, `TargetOs` (`Windows` | `Posix`), `AGY_FORCE_PYTHON` flag, probe hits
// - Outputs: Validated `Vec<String>` binary candidates, `DispatchTarget` enum, and escaped JSON dispatch plan
// - Invariants: Zero external dependencies; `#![forbid(unsafe_code)]`; zero mutable globals; zero recursion (`R09-7`); nesting depth <= 2; exact `@outputs` & length guards.

use crate::encoding_base64_json::json_escape_str;

pub const MAX_PATH_LEN: usize = 4096;
pub const MAX_BIN_NAME_LEN: usize = 128;

/// Target operating system family for native binary resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetOs {
    Windows,
    Posix,
}

/// Selected execution target in priority order (`Standalone > PathBinary > Subcommand > PythonFallback`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchTarget {
    Standalone(String),
    PathBinary(String),
    Subcommand { bin: String, subcommand: String },
    PythonFallback(String),
}

/// Validates a binary or subcommand name (ASCII alphanumeric, `-`, `_`, non-empty, not starting with `-`).
/// @outputs: 3
pub fn is_valid_bin_name(name: &str) -> bool {
    if name.is_empty() || name.len() > MAX_BIN_NAME_LEN {
        return false;
    }
    if name.starts_with('-') {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Validates a root or script path against length limits, control chars, and `..` traversal.
/// @outputs: 4
pub fn is_valid_root_dir(root: &str) -> bool {
    let trimmed = root.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_PATH_LEN {
        return false;
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return false;
    }
    let normalized = trimmed.replace('\\', "/");
    !normalized.split('/').any(|seg| seg.trim() == "..")
}

/// Normalizes separators while preserving Windows `\\?\` verbatim and `\\` UNC prefixes.
/// @outputs: 2
pub fn normalize_root_preserving_unc(root: &str) -> (String, char) {
    let trimmed = root.trim();
    if trimmed.starts_with(r"\\?\") || trimmed.starts_with(r"\\") {
        let base = trimmed.trim_end_matches(|c| c == '/' || c == '\\');
        return (base.to_string(), '\\');
    }
    let clean = trimmed.replace('\\', "/");
    (clean.trim_end_matches('/').to_string(), '/')
}

/// Builds OS-specific release binary candidate paths under `repo_root` (`R09-1`).
/// @outputs: 4
pub fn build_binary_candidates(repo_root: &str, bin_name: &str, os: TargetOs) -> Vec<String> {
    if !is_valid_root_dir(repo_root) || !is_valid_bin_name(bin_name) {
        return Vec::new();
    }
    let (base, sep) = normalize_root_preserving_unc(repo_root);
    if sep == '\\' && matches!(os, TargetOs::Windows) {
        return vec![
            format!("{}\\rust\\agy-kit\\target\\x86_64-pc-windows-gnullvm\\release\\{}.exe", base, bin_name),
            format!("{}\\rust\\agy-kit\\target\\release\\{}.exe", base, bin_name),
        ];
    }
    match os {
        TargetOs::Windows => vec![
            format!("{}/rust/agy-kit/target/x86_64-pc-windows-gnullvm/release/{}.exe", base, bin_name),
            format!("{}/rust/agy-kit/target/release/{}.exe", base, bin_name),
        ],
        TargetOs::Posix => vec![
            format!("{}/rust/agy-kit/target/release/{}", base, bin_name),
        ],
    }
}

/// Selects the highest-priority valid dispatch target matching `sync_resource_inventory.py` semantics.
/// @outputs: 8
pub fn select_dispatch_target(
    force_python: bool,
    standalone_hit: Option<&str>,
    path_hit: Option<&str>,
    agy_kit_hit: Option<&str>,
    subcommand: &str,
    py_baseline: &str,
) -> Option<DispatchTarget> {
    if force_python {
        if !py_baseline.trim().is_empty() && is_valid_root_dir(py_baseline) {
            return Some(DispatchTarget::PythonFallback(py_baseline.trim().to_string()));
        }
        return None;
    }
    if let Some(p) = standalone_hit.filter(|s| is_valid_root_dir(s)) {
        return Some(DispatchTarget::Standalone(p.trim().to_string()));
    }
    if let Some(p) = path_hit.filter(|s| is_valid_root_dir(s)) {
        return Some(DispatchTarget::PathBinary(p.trim().to_string()));
    }
    if let Some(p) = agy_kit_hit.filter(|s| is_valid_root_dir(s)) {
        if !is_valid_bin_name(subcommand) {
            return None;
        }
        return Some(DispatchTarget::Subcommand {
            bin: p.trim().to_string(),
            subcommand: subcommand.to_string(),
        });
    }
    if !py_baseline.trim().is_empty() && is_valid_root_dir(py_baseline) {
        return Some(DispatchTarget::PythonFallback(py_baseline.trim().to_string()));
    }
    None
}

/// Formats a `DispatchTarget` as a deterministic JSON plan string.
/// @outputs: 4
pub fn format_dispatch_plan_json(target: &DispatchTarget) -> String {
    match target {
        DispatchTarget::Standalone(p) => {
            format!("{{\"kind\":\"standalone\",\"bin\":\"{}\"}}", json_escape_str(p))
        }
        DispatchTarget::PathBinary(p) => {
            format!("{{\"kind\":\"path\",\"bin\":\"{}\"}}", json_escape_str(p))
        }
        DispatchTarget::Subcommand { bin, subcommand } => format!(
            "{{\"kind\":\"subcommand\",\"bin\":\"{}\",\"subcommand\":\"{}\"}}",
            json_escape_str(bin),
            json_escape_str(subcommand)
        ),
        DispatchTarget::PythonFallback(p) => {
            format!("{{\"kind\":\"python_fallback\",\"script\":\"{}\"}}", json_escape_str(p))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_windows_and_posix_candidates_golden() {
        let win = build_binary_candidates(r"C:\For Gemini\工作流\", "resource-inventory", TargetOs::Windows);
        assert_eq!(
            win,
            vec![
                String::from("C:/For Gemini/工作流/rust/agy-kit/target/x86_64-pc-windows-gnullvm/release/resource-inventory.exe"),
                String::from("C:/For Gemini/工作流/rust/agy-kit/target/release/resource-inventory.exe"),
            ]
        );
        let posix = build_binary_candidates("/home/mangala/workspace", "resource-inventory", TargetOs::Posix);
        assert_eq!(
            posix,
            vec![String::from("/home/mangala/workspace/rust/agy-kit/target/release/resource-inventory")]
        );
    }

    /// @outputs: 1
    #[test]
    fn test_priority_order_and_force_python() {
        let py = "msa/golden_py_baselines/sync_resource_inventory_baseline.py";
        assert_eq!(
            select_dispatch_target(true, Some("/bin/ri"), Some("/usr/bin/ri"), Some("/bin/agy"), "resource-inventory", py),
            Some(DispatchTarget::PythonFallback(py.to_string()))
        );
        assert_eq!(
            select_dispatch_target(false, Some("/bin/ri"), Some("/usr/bin/ri"), Some("/bin/agy"), "resource-inventory", py),
            Some(DispatchTarget::Standalone(String::from("/bin/ri")))
        );
        assert_eq!(
            select_dispatch_target(false, None, Some("/usr/bin/ri"), Some("/bin/agy"), "resource-inventory", py),
            Some(DispatchTarget::PathBinary(String::from("/usr/bin/ri")))
        );
        assert_eq!(
            select_dispatch_target(false, None, None, Some("/bin/agy"), "resource-inventory", py),
            Some(DispatchTarget::Subcommand {
                bin: String::from("/bin/agy"),
                subcommand: String::from("resource-inventory"),
            })
        );
        assert_eq!(
            select_dispatch_target(false, None, None, None, "resource-inventory", py),
            Some(DispatchTarget::PythonFallback(py.to_string()))
        );
    }

    /// @outputs: 1
    #[test]
    fn test_rejects_traversal_and_flag_injection() {
        assert_eq!(build_binary_candidates("../escape", "resource-inventory", TargetOs::Posix).is_empty(), true);
        assert_eq!(build_binary_candidates("/ok", "--flag", TargetOs::Posix).is_empty(), true);
        assert_eq!(build_binary_candidates("/ok", "bad/name", TargetOs::Posix).is_empty(), true);
        assert_eq!(is_valid_root_dir("ok\0bad"), false);
        let plan = format_dispatch_plan_json(&DispatchTarget::Standalone(String::from(r#"C:\a\"b"#)));
        assert_eq!(plan, r#"{"kind":"standalone","bin":"C:\\a\\\"b"}"#);
    }

    /// @outputs: 1
    #[test]
    fn redteam_promoted_unc_control_chars_and_invalid_subcommand_fail_closed() {
        assert_eq!(is_valid_root_dir("C:/ok/.. /secret"), false);
        assert_eq!(is_valid_root_dir("/tmp/ok\t\x1b[31m/repo"), false);
        let unc = build_binary_candidates(r"\\?\C:\For Gemini\工作流", "resource-inventory", TargetOs::Windows);
        assert_eq!(
            unc[0],
            r"\\?\C:\For Gemini\工作流\rust\agy-kit\target\x86_64-pc-windows-gnullvm\release\resource-inventory.exe"
        );
        assert_eq!(
            select_dispatch_target(false, None, None, Some("/bin/agy-kit"), "--evil", "baseline.py"),
            None
        );
    }
}

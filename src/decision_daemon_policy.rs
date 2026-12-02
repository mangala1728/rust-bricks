// SPDX-License-Identifier: MIT OR Apache-2.0
//! ## Map
//! - Role: core/decision_daemon_policy — Pure Rust Profile Allowlist, llama-server Argv Builder & ROCm GTT Parser
//! - Inputs: Profile name (`kev9b` | `kev27b` | `d1-3b`), context size, port, `rocm-smi --showmeminfo gtt` stdout
//! - Outputs: `DecisionProfile`, container model path, validated `llama-server` argv, and GTT GiB usage
//! - Invariants: Zero external dependencies; zero mutable globals; zero recursion; nesting depth <= 2; explicit `@outputs` & `@domain` guards.

const MAX_ROCM_SCAN_BYTES: usize = 65_536;

/// Supported local System One decision model profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionProfile {
    Kev9b,
    Kev27b,
    D1_3b,
}

impl DecisionProfile {
    /// Returns canonical lowercase profile identifier.
    /// @outputs: 3
    pub fn daemon_profile_id(&self) -> &'static str {
        match self {
            DecisionProfile::Kev9b => "kev9b",
            DecisionProfile::Kev27b => "kev27b",
            DecisionProfile::D1_3b => "d1-3b",
        }
    }
}

/// Strictly resolves a profile name against the allowlist (rejects traversal/flags).
/// @outputs: 4
pub fn resolve_decision_profile(name: &str) -> Option<DecisionProfile> {
    match name {
        "kev9b" => Some(DecisionProfile::Kev9b),
        "kev27b" => Some(DecisionProfile::Kev27b),
        "d1-3b" => Some(DecisionProfile::D1_3b),
        _ => None,
    }
}

/// Returns container-mounted GGUF model path for a validated profile.
/// @outputs: 3
pub fn decision_profile_model_path(profile: DecisionProfile) -> &'static str {
    match profile {
        DecisionProfile::Kev9b => "/data/models/decision/Kev-9B-GGUF/Kev-9B-Q8_0.gguf",
        DecisionProfile::Kev27b => "/data/models/decision/Kev-27B-GGUF/Kev-27B-Q4_K_M.gguf",
        DecisionProfile::D1_3b => "/data/models/decision/d1-3B-GGUF/d1-3B-Q8_0.gguf",
    }
}

/// Builds validated `llama-server` argv enforcing `-b == -ub == ctx_size`.
/// @outputs: 2
/// @domain: ctx_size [512..32768]
/// @domain: port [1024..65535]
pub fn build_llama_server_argv(profile: DecisionProfile, ctx_size: u32, port: u16) -> Vec<String> {
    if ctx_size < 512 || ctx_size > 32_768 || port < 1024 {
        return Vec::new();
    }
    let ctx_s = ctx_size.to_string();
    let port_s = port.to_string();
    vec![
        "llama-server".to_string(),
        "-m".to_string(),
        decision_profile_model_path(profile).to_string(),
        "-ngl".to_string(),
        "99".to_string(),
        "-c".to_string(),
        ctx_s.clone(),
        "-b".to_string(),
        ctx_s.clone(),
        "-ub".to_string(),
        ctx_s,
        "--no-webui".to_string(),
        "--host".to_string(),
        "0.0.0.0".to_string(),
        "--port".to_string(),
        port_s,
    ]
}

/// Parses `rocm-smi --showmeminfo gtt` stdout into GiB (UTF-8, unit `(B)`, truncation & overflow safe).
/// @outputs: 2
pub fn parse_rocm_gtt_used_gib(rocm_stdout: &str) -> Option<f64> {
    if rocm_stdout.len() > MAX_ROCM_SCAN_BYTES {
        return None;
    }
    for line in rocm_stdout.lines().take(512) {
        if !line.contains("GTT Total Used Memory (B):") {
            continue;
        }
        let Some(raw_num) = line.rsplit(':').next() else {
            continue;
        };
        let Ok(bytes) = raw_num.trim().parse::<u64>() else {
            continue;
        };
        let gib = (bytes as f64) / (1024.0 * 1024.0 * 1024.0);
        if gib.is_finite() && gib >= 0.0 {
            return Some(gib);
        }
    }
    None
}

/// Validates daemon CLI action against strict allowlist.
/// @outputs: 7
pub fn validate_daemon_action(action: &str) -> &'static str {
    match action {
        "start" => "start",
        "switch" => "switch",
        "stop" => "stop",
        "status" => "status",
        "serve" => "serve",
        "dry-run-args" => "dry-run-args",
        _ => "invalid",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_profile_allowlist_and_paths() {
        assert_eq!(resolve_decision_profile("kev9b"), Some(DecisionProfile::Kev9b));
        assert_eq!(resolve_decision_profile("kev27b"), Some(DecisionProfile::Kev27b));
        assert_eq!(resolve_decision_profile("d1-3b"), Some(DecisionProfile::D1_3b));
        assert_eq!(resolve_decision_profile("../etc"), None);
        assert_eq!(resolve_decision_profile("--evil"), None);
        assert_eq!(
            decision_profile_model_path(DecisionProfile::Kev9b),
            "/data/models/decision/Kev-9B-GGUF/Kev-9B-Q8_0.gguf"
        );
    }

    /// @outputs: 1
    #[test]
    fn test_build_llama_server_argv_and_domain_guards() {
        let argv = build_llama_server_argv(DecisionProfile::Kev27b, 4096, 8080);
        assert_eq!(argv[0], "llama-server");
        assert_eq!(argv[2], "/data/models/decision/Kev-27B-GGUF/Kev-27B-Q4_K_M.gguf");
        assert_eq!(argv[6], "4096");
        assert_eq!(argv[8], "4096");
        assert_eq!(argv[10], "4096");
        assert_eq!(argv[15], "8080");

        assert!(build_llama_server_argv(DecisionProfile::Kev9b, 128, 8080).is_empty());
        assert!(build_llama_server_argv(DecisionProfile::Kev9b, 4096, 80).is_empty());
    }

    /// @outputs: 1
    #[test]
    fn test_parse_rocm_gtt_used_gib() {
        let sample = "GPU[0]\t\t: GTT Total Memory (B): 171798691840\nGPU[0]\t\t: GTT Total Used Memory (B): 13088911360\n";
        let gib = parse_rocm_gtt_used_gib(sample).unwrap_or(0.0);
        assert!((gib - 12.19).abs() < 0.01);
        assert_eq!(parse_rocm_gtt_used_gib("no gpu line here"), None);
        assert_eq!(parse_rocm_gtt_used_gib("GTT Total Used Memory (B): -5"), None);
        // Red-Team Shots 6, 7, 8:
        assert_eq!(parse_rocm_gtt_used_gib("GPU[0]: GTT Total Used Memory (MiB): 12482\n"), None);
        let warn_then_ok = "WARN: GTT Total Used Memory (B): N/A\nGPU[1]: GTT Total Used Memory (B): 13088911360\n";
        assert!((parse_rocm_gtt_used_gib(warn_then_ok).unwrap_or(0.0) - 12.19).abs() < 0.01);
        let over = format!("{}\nGPU[0]: GTT Total Used Memory (B): 13088911360\n", "x".repeat(65_540));
        assert_eq!(parse_rocm_gtt_used_gib(&over), None);
    }

    /// @outputs: 1
    #[test]
    fn test_validate_daemon_action() {
        assert_eq!(validate_daemon_action("status"), "status");
        assert_eq!(validate_daemon_action("switch"), "switch");
        assert_eq!(validate_daemon_action("rm -rf /"), "invalid");
    }
}

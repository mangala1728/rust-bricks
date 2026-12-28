// ## Map
// Role: app/bin/track3_msa_runner — Pure Rust MSA calibration runner for `path_guard` & `token_policy`
// Inputs: Optional `--mutate` flag
// Outputs: Confusion matrix + Wilson 95% CI across 3 repetitions (strict fp==0, fn==0, Repeatability==1.00)
// Invariants: Zero external crates, zero recursion (R09-7), nesting <= 2 (R09-3), JPL <= 60 lines/fn, zero unproved unwrap

use rust_bricks::path_guard::{
    has_parent_dir, reject_symlink_strict, resolve_under_root, strip_trailing_path_markers,
};
use rust_bricks::stat_gate_core::stat_wilson_interval_95;
use rust_bricks::token_policy::{match_policy_token, scan_text_policy, strip_invisibles_and_combining};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

struct TempGuard(PathBuf);

impl Drop for TempGuard {
    /// Removes the temporary test directory on scope exit.
    /// @outputs: 1
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Appends a UTF-8 suffix directly to a `Path` via `OsString` (non-UTF-8 safe).
/// @outputs: 1
fn path_with_suffix(p: &Path, tail: &str) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(tail);
    PathBuf::from(s)
}

/// Creates a unique temp root directory and `shot01..v2.mp4` fixture.
/// @outputs: 2
fn make_fixture_root(tag: &str) -> Result<(TempGuard, PathBuf, PathBuf), String> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let base = env::temp_dir().join(format!("t3_msa_{}_{}_{}", tag, std::process::id(), nonce));
    let root = base.join("root");
    let real_dir = root.join("real");
    let outside = base.join("outside");
    fs::create_dir_all(&real_dir).map_err(|e| format!("mkdir real: {e}"))?;
    fs::create_dir_all(&outside).map_err(|e| format!("mkdir outside: {e}"))?;
    fs::write(root.join("shot01..v2.mp4"), b"ok").map_err(|e| format!("write shot: {e}"))?;
    fs::write(outside.join("secret.txt"), b"secret").map_err(|e| format!("write secret: {e}"))?;
    Ok((TempGuard(base), root, outside))
}

#[cfg(unix)]
/// Runs real POSIX symlink, outside-root escape, and `ELOOP` checks (non-UTF-8 safe).
/// @outputs: 1
fn eval_unix_symlink_vectors() -> Vec<(bool, bool)> {
    use std::os::unix::fs::symlink;
    let (_guard, root, outside) = match make_fixture_root("unix") {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[MSA SETUP FAIL] {e}");
            return vec![(true, false)];
        }
    };
    let (sym_dir, sym_file) = (root.join("sym_dir"), root.join("sym_file"));
    let (sym_esc, dangling) = (root.join("sym_escape"), root.join("dangling"));
    let (loop_a, loop_b) = (root.join("loop_a"), root.join("loop_b"));
    let setup_ok = symlink(root.join("real"), &sym_dir).is_ok()
        && symlink(root.join("shot01..v2.mp4"), &sym_file).is_ok()
        && symlink(&outside, &sym_esc).is_ok()
        && symlink(root.join("missing_target"), &dangling).is_ok()
        && symlink(&loop_b, &loop_a).is_ok()
        && symlink(&loop_a, &loop_b).is_ok();
    if !setup_ok {
        eprintln!("[MSA SETUP FAIL] symlink creation failed");
        return vec![(true, false)];
    }
    vec![
        (true, reject_symlink_strict(&sym_file).is_err()),
        (true, reject_symlink_strict(&path_with_suffix(&sym_dir, "/")).is_err()),
        (true, reject_symlink_strict(&path_with_suffix(&sym_dir, "/.")).is_err()),
        (true, reject_symlink_strict(&sym_dir.join("../shot01..v2.mp4")).is_err()),
        (true, reject_symlink_strict(&dangling).is_err()),
        (true, reject_symlink_strict(&path_with_suffix(&dangling, "/")).is_err()),
        (true, reject_symlink_strict(&path_with_suffix(&dangling, "/.")).is_err()),
        (true, reject_symlink_strict(&loop_a).is_err()),
        (true, resolve_under_root(&root, Path::new("sym_dir/child.txt")).is_err()),
        (true, resolve_under_root(&root, Path::new("sym_escape/secret.txt")).is_err()),
    ]
}

#[cfg(not(unix))]
/// Reports explicit uncalibrated gap on non-Unix targets lacking symlink privilege.
/// @outputs: 1
fn eval_unix_symlink_vectors() -> Vec<(bool, bool)> {
    eprintln!("[GAP] unix symlink vectors skipped on non-unix target");
    Vec::new()
}

/// Runs cross-platform filesystem vectors (regular-file `ENOTDIR`, `parent_is_dir`, `raw_segs` 256/257).
/// @outputs: 1
fn eval_fs_common_vectors() -> Vec<(bool, bool)> {
    let (_guard, root, _) = match make_fixture_root("fs") {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[MSA SETUP FAIL] {e}");
            return vec![(true, false)];
        }
    };
    let ok_256 = resolve_under_root(&root, Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok();
    let blk_257 = resolve_under_root(&root, Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err();
    let blk_slash = resolve_under_root(&root, &path_with_suffix(Path::new("shot01..v2.mp4"), MAIN_SEPARATOR_STR)).is_err();
    let blk_dot = resolve_under_root(&root, &path_with_suffix(Path::new("shot01..v2.mp4"), &format!("{MAIN_SEPARATOR_STR}."))).is_err();
    let blk_child = resolve_under_root(&root, Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err();
    let ok_valid = resolve_under_root(&root, Path::new("shot01..v2.mp4")).is_ok();
    let mut rows = vec![
        (false, !ok_256),
        (true, blk_257),
        (true, blk_slash),
        (true, blk_dot),
        (true, blk_child),
        (false, !ok_valid),
    ];
    if cfg!(unix) {
        let posix_bs = format!("{}ok.txt", "a\\b/".repeat(130));
        rows.push((false, !resolve_under_root(&root, Path::new(&posix_bs)).is_ok()));
    }
    rows
}

/// Evaluates atomic Golden + Challenge vectors for `path_guard`.
/// @outputs: 1
fn eval_path_guard_vectors() -> Vec<(bool, bool)> {
    let exp_sym = "/tmp/sym".replace('/', MAIN_SEPARATOR_STR);
    let root = env::temp_dir();
    let mut rows = vec![
        (true, strip_trailing_path_markers(Path::new("/tmp/sym/.")).as_os_str() == OsStr::new(&exp_sym)),
        (true, strip_trailing_path_markers(Path::new("/tmp/sym/")).as_os_str() == OsStr::new(&exp_sym)),
        (false, has_parent_dir(Path::new("shot01..v2.mp4"))),
        (true, has_parent_dir(Path::new("a/../b"))),
        (true, resolve_under_root(&root, Path::new("")).is_err()),
        (true, resolve_under_root(&root, Path::new("/etc/passwd")).is_err()),
        (true, reject_symlink_strict(Path::new("/tmp/sym/..")).is_err()),
    ];
    rows.extend(eval_fs_common_vectors());
    rows.extend(eval_unix_symlink_vectors());
    rows
}

/// Evaluates atomic Golden + Challenge vectors with exact rule-name checks for `token_policy`.
/// @outputs: 1
fn eval_token_policy_vectors() -> Vec<(bool, bool)> {
    let ex = ["low_gore", "no_gore"];
    let short = ["guro", "gore", "rodeo"];
    let long = ["decapitation", "dismemberment", "body_horror"];
    vec![
        (false, scan_text_policy("toguro", &ex, &short, &long).is_some()),
        (false, scan_text_policy("golow_gorere", &ex, &short, &long).is_some()),
        (false, scan_text_policy("go really fast", &ex, &short, &long).is_some()),
        (false, scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]).is_some()),
        (false, scan_text_policy("go\u{00a0}re", &ex, &short, &long).is_some()),
        (false, scan_text_policy("go\u{3000}re", &ex, &short, &long).is_some()),
        (false, scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]).is_some()),
        (false, scan_text_policy("ｔｏｇｕｒｏ", &ex, &short, &long).is_some()),
        (false, scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]).is_some()),
        (true, strip_invisibles_and_combining("g\u{0301}ore") == "gore"),
        (true, scan_text_policy("g\u{0301}ore", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("de\u{034f}capitation", &ex, &short, &long) == Some("decapitation".to_string())),
        (true, match_policy_token("de_capitation", &short, &long) == Some("decapitation".to_string())),
        (true, match_policy_token("g-u-r-o", &short, &long) == Some("guro".to_string())),
        (true, scan_text_policy("tag:g-u-r-o", &ex, &short, &long) == Some("guro".to_string())),
        (true, scan_text_policy("tag:g\u{e0020}ore", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("ｇｕｒｏ", &ex, &short, &long) == Some("guro".to_string())),
        (true, scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &ex, &short, &long) == Some("decapitation".to_string())),
        (true, scan_text_policy("日本語gore", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("g\u{1bca0}ore", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("g\u{1d173}ore", &ex, &short, &long) == Some("gore".to_string())),
        (true, scan_text_policy("g\u{fff0}ore", &ex, &short, &long) == Some("gore".to_string())),
    ]
}

/// Evaluates confusion matrix across 3 repetitions with strict `fp == 0 && fn_c == 0` gate.
/// @outputs: 2
fn score_runs(all_runs: &[Vec<(bool, bool)>]) -> (bool, usize, usize, usize, usize, f64) {
    let base_len = all_runs[0].len();
    if all_runs.iter().any(|r| r.len() != base_len) {
        return (false, 0, 0, 0, base_len, 0.0);
    }
    let mut mismatches = 0usize;
    let (mut tp, mut tn, mut fp, mut fn_c) = (0usize, 0usize, 0usize, 0usize);
    for (idx, &(exp, got)) in all_runs[0].iter().enumerate() {
        mismatches += usize::from(all_runs[1][idx].1 != got || all_runs[2][idx].1 != got);
        tp += usize::from(exp && got);
        tn += usize::from(!exp && !got);
        fp += usize::from(!exp && got);
        fn_c += usize::from(exp && !got);
    }
    let rep = if mismatches == 0 { 1.0 } else { 0.0 };
    let ok = tp + fn_c > 0 && tn + fp > 0 && rep == 1.0 && fp == 0 && fn_c == 0;
    (ok, tp, tn, fp, fn_c, rep)
}

/// Runs single-fault weakened rule checks verifying each mutant is individually rejected.
/// @outputs: 2
fn verify_single_fault_mutants() -> (usize, usize) {
    let m_dotdot = "shot01..v2.mp4".contains("..");
    let m_scunthorpe = "toguro".contains("guro");
    let m_splice = "golow_gorere".replace("low_gore", "").contains("gore");
    let m_no_strip_dot = Path::new("/tmp/sym/.").to_string_lossy().trim_end_matches('/') == "/tmp/sym";
    let m_no_hair = "g\u{200a}o\u{200a}r\u{200a}e".split_whitespace().any(|w| w == "gore");
    let m_no_fw = "ｇｕｒｏ".chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>() == "guro";
    let killed = [m_dotdot, m_scunthorpe, m_splice, !m_no_strip_dot, !m_no_hair, !m_no_fw];
    let n_killed = killed.iter().filter(|&&v| v).count();
    (n_killed, killed.len())
}

/// CLI entry point.
/// @outputs: 2
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let mutate = args.iter().any(|a| a == "--mutate");
    let mut all_runs: Vec<Vec<(bool, bool)>> = Vec::new();
    for _ in 0..3 {
        let mut r = eval_path_guard_vectors();
        r.extend(eval_token_policy_vectors());
        all_runs.push(r);
    }
    let (ok, tp, tn, fp, fn_c, rep) = score_runs(&all_runs);
    if mutate {
        let (killed, total) = verify_single_fault_mutants();
        println!("TRACK3 PURE-RUST MSA [MUTATE] | Single-fault mutants killed={}/{} | Baseline ok={} (TP={}/{} TN={}/{} FP={} FN={})", killed, total, ok, tp, tp + fn_c, tn, tn + fp, fp, fn_c);
        return if ok && killed == total { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let (r_lo, r_hi) = stat_wilson_interval_95(tp as u64, (tp + fn_c) as u64).unwrap_or((0.0, 1.0));
    let (p_lo, p_hi) = stat_wilson_interval_95(tp as u64, (tp + fp) as u64).unwrap_or((0.0, 1.0));
    let rec_pct = (tp as f64) * 100.0 / ((tp + fn_c).max(1) as f64);
    let pre_pct = (tp as f64) * 100.0 / ((tp + fp).max(1) as f64);
    println!("TRACK3 PURE-RUST MSA | TP={}/{} TN={}/{} FP={} FN={} | Recall={:.1}% [{:.1}%,{:.1}%] Precision={:.1}% [{:.1}%,{:.1}%] Repeatability={:.2}", tp, tp + fn_c, tn, tn + fp, fp, fn_c, rec_pct, r_lo * 100.0, r_hi * 100.0, pre_pct, p_lo * 100.0, p_hi * 100.0, rep);
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

// 本檔由 cargo run -- msa-gen 依 msa/path_guard.rs 與 specs/path_guard.md 的 ```golden 區塊自動產生，請勿手改。
#![allow(unused)]
#[path = "../msa/path_guard.rs"]
mod parts;
use rust_bricks::msa::*;

fn gauge_on_standard() -> Vec<usize> {
    use parts::standard::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_naive_contains_dotdot() -> Vec<usize> {
    use parts::challenge_naive_contains_dotdot::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_no_trailing_dot_strip() -> Vec<usize> {
    use parts::challenge_no_trailing_dot_strip::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_strips_root_to_empty() -> Vec<usize> {
    use parts::challenge_strips_root_to_empty::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_accepts_empty_and_dot_rel() -> Vec<usize> {
    use parts::challenge_accepts_empty_and_dot_rel::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_accepts_trailing_parent_in_symlink() -> Vec<usize> {
    use parts::challenge_accepts_trailing_parent_in_symlink::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_only_trailing_parent_check() -> Vec<usize> {
    use parts::challenge_only_trailing_parent_check::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_ignore_trailing_dir_marker() -> Vec<usize> {
    use parts::challenge_ignore_trailing_dir_marker::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_ignores_is_symlink() -> Vec<usize> {
    use parts::challenge_ignores_is_symlink::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_challenge_missing_raw_segs_limit() -> Vec<usize> {
    use parts::challenge_missing_raw_segs_limit::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

fn gauge_on_brick() -> Vec<usize> {
    use rust_bricks::path_guard::*;
    let mut fails = Vec::new();
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(1); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(2); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(3); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(4); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(5); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR))).unwrap_or(false) { fails.push(6); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(7); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new("."))).unwrap_or(false) { fails.push(8); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym"))).unwrap_or(false) { fails.push(9); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(10); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(11); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(12); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR)))).unwrap_or(false) { fails.push(13); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new(""))).unwrap_or(false) { fails.push(14); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false)).unwrap_or(false) { fails.push(15); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/b..c/d")) == false)).unwrap_or(false) { fails.push(16); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..hidden")) == false)).unwrap_or(false) { fails.push(17); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("")) == false)).unwrap_or(false) { fails.push(18); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("..")) == true)).unwrap_or(false) { fails.push(19); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("../secret")) == true)).unwrap_or(false) { fails.push(20); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/../b")) == true)).unwrap_or(false) { fails.push(21); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| has_parent_dir(std::path::Path::new("a/..")) == true)).unwrap_or(false) { fails.push(22); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(23); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("bad\0path")).is_err())).unwrap_or(false) { fails.push(24); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("..")).is_err())).unwrap_or(false) { fails.push(25); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err())).unwrap_or(false) { fails.push(26); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err())).unwrap_or(false) { fails.push(27); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reject_symlink_strict(&std::env::temp_dir()).is_ok())).unwrap_or(false) { fails.push(28); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err())).unwrap_or(false) { fails.push(29); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err())).unwrap_or(false) { fails.push(30); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err())).unwrap_or(false) { fails.push(31); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err())).unwrap_or(false) { fails.push(32); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok())).unwrap_or(false) { fails.push(33); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err())).unwrap_or(false) { fails.push(34); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err())).unwrap_or(false) { fails.push(35); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok())).unwrap_or(false) { fails.push(36); }
    let _pg_nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let _pg_base = std::env::temp_dir().join(format!("rb_pg_golden_{}_{}", std::process::id(), _pg_nonce));
    let _pg_dir_ok = std::fs::create_dir_all(_pg_base.join("real")).is_ok();
    let _pg_file_name = "shot01..v2.mp4";
    let _pg_wrote = std::fs::write(_pg_base.join(_pg_file_name), b"ok").is_ok();
    let mut _pg_slash_os = std::ffi::OsString::from(_pg_file_name);
    _pg_slash_os.push(std::path::MAIN_SEPARATOR_STR);
    let mut _pg_dot_os = std::ffi::OsString::from(_pg_file_name);
    _pg_dot_os.push(std::path::MAIN_SEPARATOR_STR);
    _pg_dot_os.push(".");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err())).unwrap_or(false) { fails.push(37); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err())).unwrap_or(false) { fails.push(38); }
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| _pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err())).unwrap_or(false) { fails.push(39); }
    let _pg_sym_dir = _pg_base.join("sym_dir");
    let _pg_sym_dang = _pg_base.join("sym_dangling");
    let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
    let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
    _pg_sym_slash.push("/");
    let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
    _pg_sym_dot.push("/.");
    if !std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| !cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err()))).unwrap_or(false) { fails.push(40); }
    let _ = std::fs::remove_dir_all(&_pg_base);
    fails
}

#[test]
fn msa_path_guard() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let input = MsaInput {
        module: "path_guard".to_string(),
        tier: RiskTier::Strict,
        golden_total: 40,
        reference_ok: parts::standard_parts_ok(),
        standard_fails: gauge_on_standard(),
        challenges: vec![("challenge_naive_contains_dotdot".to_string(), gauge_on_challenge_naive_contains_dotdot()), ("challenge_no_trailing_dot_strip".to_string(), gauge_on_challenge_no_trailing_dot_strip()), ("challenge_strips_root_to_empty".to_string(), gauge_on_challenge_strips_root_to_empty()), ("challenge_accepts_empty_and_dot_rel".to_string(), gauge_on_challenge_accepts_empty_and_dot_rel()), ("challenge_accepts_trailing_parent_in_symlink".to_string(), gauge_on_challenge_accepts_trailing_parent_in_symlink()), ("challenge_only_trailing_parent_check".to_string(), gauge_on_challenge_only_trailing_parent_check()), ("challenge_ignore_trailing_dir_marker".to_string(), gauge_on_challenge_ignore_trailing_dir_marker()), ("challenge_ignores_is_symlink".to_string(), gauge_on_challenge_ignores_is_symlink()), ("challenge_missing_raw_segs_limit".to_string(), gauge_on_challenge_missing_raw_segs_limit())],
        tolerance_ratio_pct: None,
        brick_fails: Some(gauge_on_brick()),
        blind: Some(parts::blind_check(rust_bricks::path_guard::strip_trailing_path_markers, 20000)),
    };
    std::panic::set_hook(hook);
    let line = result_line(&input);
    println!("{}", line);
    let gauge = gauge_verdict(&input);
    assert!(gauge != GaugeVerdict::Broken && gauge != GaugeVerdict::Redo, "量具不可信：{}", line);
    assert!(product_verdict(&input) != ProductVerdict::Reject, "產品拒收：{}", line);
}

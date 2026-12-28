use rust_bricks::path_guard::{
    has_parent_dir, reject_symlink_strict, resolve_under_root, strip_trailing_path_markers,
};
use std::path::{Path, PathBuf};

#[test]
fn strip_trailing_markers_handles_slashes_dots_and_filenames() {
    use std::ffi::OsStr;
    use std::path::MAIN_SEPARATOR_STR;
    let s_sym = "/tmp/sym".replace('/', MAIN_SEPARATOR_STR);
    let s_shot = "dir/shot01..v2.mp4".replace('/', MAIN_SEPARATOR_STR);
    let s_a = "dir/a.".replace('/', MAIN_SEPARATOR_STR);
    let s_hid = "dir/.hidden".replace('/', MAIN_SEPARATOR_STR);
    let s_par = "dir/..".replace('/', MAIN_SEPARATOR_STR);
    assert_eq!(strip_trailing_path_markers(Path::new("/tmp/sym/")).as_os_str(), OsStr::new(&s_sym));
    assert_eq!(strip_trailing_path_markers(Path::new("/tmp/sym///")).as_os_str(), OsStr::new(&s_sym));
    assert_eq!(strip_trailing_path_markers(Path::new("/tmp/sym/.")).as_os_str(), OsStr::new(&s_sym));
    assert_eq!(strip_trailing_path_markers(Path::new("/tmp/sym/././")).as_os_str(), OsStr::new(&s_sym));
    assert_eq!(strip_trailing_path_markers(Path::new("/")).as_os_str(), OsStr::new(MAIN_SEPARATOR_STR));
    assert_eq!(strip_trailing_path_markers(Path::new("/.")).as_os_str(), OsStr::new(MAIN_SEPARATOR_STR));
    assert_eq!(strip_trailing_path_markers(Path::new(".")).as_os_str(), OsStr::new("."));
    assert_eq!(strip_trailing_path_markers(Path::new("./")).as_os_str(), OsStr::new("."));
    assert_eq!(strip_trailing_path_markers(Path::new("sym/.")).as_os_str(), OsStr::new("sym"));
    assert_eq!(strip_trailing_path_markers(Path::new("dir/shot01..v2.mp4")).as_os_str(), OsStr::new(&s_shot));
    assert_eq!(strip_trailing_path_markers(Path::new("dir/a.")).as_os_str(), OsStr::new(&s_a));
    assert_eq!(strip_trailing_path_markers(Path::new("dir/.hidden")).as_os_str(), OsStr::new(&s_hid));
    assert_eq!(strip_trailing_path_markers(Path::new("dir/..")).as_os_str(), OsStr::new(&s_par));
    assert_eq!(strip_trailing_path_markers(Path::new("")).as_os_str(), OsStr::new(""));
}

#[test]
fn has_parent_dir_allows_dotdot_in_filename_and_blocks_real_traversal() {
    assert!(!has_parent_dir(Path::new("shot01..v2.mp4")));
    assert!(!has_parent_dir(Path::new("a/b..c/d")));
    assert!(!has_parent_dir(Path::new("..hidden")));
    assert!(!has_parent_dir(Path::new("")));
    assert!(!has_parent_dir(Path::new("sub/01_001.jpg")));

    assert!(has_parent_dir(Path::new("..")));
    assert!(has_parent_dir(Path::new("../secret")));
    assert!(has_parent_dir(Path::new("a/../b")));
    assert!(has_parent_dir(Path::new("a/..")));
}

#[test]
fn reject_symlink_strict_rejects_empty_nul_and_trailing_parent() {
    assert!(reject_symlink_strict(Path::new("")).is_err());
    assert!(reject_symlink_strict(Path::new("bad\0path")).is_err());
    assert!(reject_symlink_strict(Path::new("..")).is_err());
    assert!(reject_symlink_strict(Path::new("/tmp/sym/..")).is_err());
    assert!(reject_symlink_strict(Path::new("/tmp/sym/../")).is_err());
    assert!(reject_symlink_strict(&std::env::temp_dir()).is_ok());
}

#[test]
fn resolve_under_root_blocks_empty_dot_absolute_and_parent() {
    let root = std::env::temp_dir();
    assert!(resolve_under_root(Path::new(""), Path::new("a.txt")).is_err());
    assert!(resolve_under_root(&root, Path::new("")).is_err());
    assert!(resolve_under_root(&root, Path::new(".")).is_err());
    assert!(resolve_under_root(&root, Path::new("./.")).is_err());
    assert!(resolve_under_root(&root, Path::new("/etc/passwd")).is_err());
    assert!(resolve_under_root(&root, Path::new("../escape")).is_err());
    assert!(resolve_under_root(&root, Path::new("sub/../../escape")).is_err());
    assert!(resolve_under_root(&root, Path::new("bad\0name")).is_err());
    assert!(resolve_under_root(&root, Path::new("shot01..v2.mp4")).is_ok());
}

#[cfg(unix)]
#[test]
fn posix_symlinks_trailing_slash_dot_dangling_and_loops_are_rejected() {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("rb_path_guard_{}_{}", std::process::id(), nonce));
    let root = base.join("root");
    let outside = base.join("outside");
    let real_dir = root.join("real_dir");
    assert!(fs::create_dir_all(&real_dir).is_ok());
    assert!(fs::create_dir_all(&outside).is_ok());

    let valid_file = root.join("shot01..v2.mp4");
    let inside_file = real_dir.join("inside.txt");
    let outside_file = outside.join("secret.txt");
    assert!(fs::write(&valid_file, b"ok").is_ok());
    assert!(fs::write(&inside_file, b"in").is_ok());
    assert!(fs::write(&outside_file, b"out").is_ok());

    let sym_file = root.join("sym_file");
    let sym_dir = root.join("sym_dir");
    let sym_escape = root.join("sym_escape");
    let dangling = root.join("dangling");
    let loop_a = root.join("loop_a");
    let loop_b = root.join("loop_b");
    assert!(symlink(&valid_file, &sym_file).is_ok());
    assert!(symlink(&real_dir, &sym_dir).is_ok());
    assert!(symlink(&outside, &sym_escape).is_ok());
    assert!(symlink(root.join("does_not_exist"), &dangling).is_ok());
    assert!(symlink(&loop_b, &loop_a).is_ok());
    assert!(symlink(&loop_a, &loop_b).is_ok());

    // Direct symlink rejections including trailing `/` and `/.` (OsString byte-safe for non-UTF-8 TMPDIR)
    let append_os = |p: &Path, tail: &str| -> PathBuf {
        let mut s = p.as_os_str().to_os_string();
        s.push(tail);
        PathBuf::from(s)
    };
    let sym_dir_slash = append_os(&sym_dir, "/");
    let sym_dir_slashes = append_os(&sym_dir, "///");
    let sym_dir_dot = append_os(&sym_dir, "/.");
    let sym_dir_dot_slash = append_os(&sym_dir, "/././");
    let sym_dir_parent = append_os(&sym_dir, "/..");
    let dangling_slash = append_os(&dangling, "/");
    let dangling_dot = append_os(&dangling, "/.");

    assert!(reject_symlink_strict(&sym_file).is_err());
    assert!(reject_symlink_strict(&sym_dir).is_err());
    assert!(reject_symlink_strict(&sym_dir_slash).is_err());
    assert!(reject_symlink_strict(&sym_dir_slashes).is_err());
    assert!(reject_symlink_strict(&sym_dir_dot).is_err());
    assert!(reject_symlink_strict(&sym_dir_dot_slash).is_err());
    assert!(reject_symlink_strict(&sym_dir_parent).is_err());
    assert!(reject_symlink_strict(&dangling).is_err());
    assert!(reject_symlink_strict(&dangling_slash).is_err());
    assert!(reject_symlink_strict(&dangling_dot).is_err());
    assert!(reject_symlink_strict(&loop_a).is_err());
    assert!(reject_symlink_strict(&loop_a.join("child")).is_err());

    // resolve_under_root rejections
    assert!(resolve_under_root(&root, Path::new("sym_file")).is_err());
    assert!(resolve_under_root(&root, Path::new("sym_dir")).is_err());
    assert!(resolve_under_root(&root, Path::new("sym_dir/")).is_err());
    assert!(resolve_under_root(&root, Path::new("sym_dir/.")).is_err());
    assert!(resolve_under_root(&root, Path::new("sym_dir/inside.txt")).is_err());
    assert!(resolve_under_root(&root, Path::new("sym_escape/secret.txt")).is_err());
    assert!(resolve_under_root(&root, Path::new("dangling")).is_err());
    assert!(resolve_under_root(&root, Path::new("loop_a")).is_err());
    assert!(resolve_under_root(&root, Path::new("shot01..v2.mp4/child")).is_err());
    assert!(resolve_under_root(&root, Path::new("shot01..v2.mp4/")).is_err());
    assert!(resolve_under_root(&root, Path::new("shot01..v2.mp4/.")).is_err());
    assert!(reject_symlink_strict(&sym_dir.join("../shot01..v2.mp4")).is_err());
    let deep_curdir = format!("{}ok.txt", "./".repeat(300));
    assert!(resolve_under_root(&root, Path::new(&deep_curdir)).is_err());

    // Round 2 Shot 2: literal backslash in POSIX filenames is not a separator (130 real segments <= 256)
    let posix_bs_130 = format!("{}ok.txt", "a\\b/".repeat(130));
    assert!(resolve_under_root(&root, Path::new(&posix_bs_130)).is_ok());

    // Round 2 Shot 4: traversing through a regular file must fail
    assert!(resolve_under_root(&root, Path::new("shot01..v2.mp4/new_sub")).is_err());

    // Valid existing and not-yet-created nested paths
    let canon_root = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
    let resolved_valid = resolve_under_root(&root, Path::new("shot01..v2.mp4"));
    assert_eq!(resolved_valid, Ok(canon_root.join("shot01..v2.mp4")));
    let resolved_new = resolve_under_root(&root, Path::new("sub/01_001.jpg"));
    assert_eq!(resolved_new, Ok(canon_root.join("sub/01_001.jpg")));

    let _ = fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn windows_trailing_backslash_and_regular_file_descend_are_rejected() {
    use std::fs;
    let base = std::env::temp_dir().join(format!("rb_pg_win_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    assert!(fs::create_dir_all(&base).is_ok());
    assert!(fs::write(base.join("existing_file"), b"ok").is_ok());
    assert!(resolve_under_root(&base, Path::new(r"existing_file\")).is_err());
    assert!(resolve_under_root(&base, Path::new(r"existing_file\.")).is_err());
    assert!(resolve_under_root(&base, Path::new(r"existing_file\new_sub")).is_err());
    let _ = fs::remove_dir_all(&base);
}

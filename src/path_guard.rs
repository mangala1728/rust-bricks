// ## Map
// Role: core/path_guard — POSIX 路徑與 Symlink 嚴格防護（剝尾端 `/` 與 `/.`、`Component::ParentDir` 檢查、越界解析）。
// Inputs: 根目錄與目標路徑切片 `&Path`。
// Outputs: 規範化路徑 `PathBuf`、穿越布林值、嚴格安全檢查結果 `Result<(), String>` 或 `Result<PathBuf, String>`。
// Invariants: 零外部依賴、零全域可變狀態、無遞迴、單一函式 <= 60 行、巢狀深度 <= 2、零 unproved unwrap/unsafe。

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

const MAX_PATH_COMPONENTS: usize = 256;

/// @outputs: 2
fn has_nul_byte(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().contains(&0)
}

/// @outputs: 2
/// @domain: b [0..127]
fn is_sep_byte(b: u8) -> bool {
    if b > 127 {
        return false;
    }
    std::path::is_separator(char::from(b))
}

/// 剝除尾端冗餘的 `/` 與 `/.` 標記，避免 POSIX `lstat` 跟隨 symlink；保留 `/`、`.`、`dir/..` 與檔名內點號。
/// @outputs: 1
pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        out.push(comp.as_os_str());
    }
    out
}

/// 基於 `Component::ParentDir` 判斷是否含真實 `..` 穿越成分（合法檔名 `shot01..v2.mp4` 回傳 `false`）。
/// @outputs: 2
pub fn has_parent_dir(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::ParentDir))
}

/// 嚴格拒絕 symlink（leaf-only `lstat`，剝除尾端 `/`、`/.` 並擋懸空 symlink與任意位置 `..`）；非 `NotFound` 之 IO 錯誤一律 Fail-Closed。
/// @outputs: 2
pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() || has_nul_byte(path) {
        return Err("empty or NUL path rejected".to_string());
    }
    let target = strip_trailing_path_markers(path);
    if target.as_os_str().is_empty() || has_parent_dir(&target) {
        return Err(format!("invalid or parent path component: {}", path.display()));
    }
    match fs::symlink_metadata(&target) {
        Ok(meta) if meta.file_type().is_symlink() => Err(format!("symlink rejected: {}", path.display())),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("symlink_metadata failed fail-closed ({}): {}", path.display(), e)),
    }
}

/// @outputs: 2
fn has_trailing_dir_marker(path: &Path) -> bool {
    let orig = path.as_os_str().as_encoded_bytes();
    let mut b = orig;
    loop {
        if b.last().is_some_and(|&last| is_sep_byte(last)) {
            b = &b[..b.len() - 1];
        } else if b.len() >= 2 && b[b.len() - 1] == b'.' && is_sep_byte(b[b.len() - 2]) {
            b = &b[..b.len() - 2];
        } else {
            break;
        }
    }
    b.len() < orig.len()
}

/// @outputs: 2
fn validate_rel_components(rel: &Path) -> Result<Vec<OsString>, String> {
    if rel.as_os_str().is_empty() || has_nul_byte(rel) || rel.is_absolute() {
        return Err(format!("unsafe relative path: {}", rel.display()));
    }
    let raw_segs = rel.as_os_str().as_encoded_bytes().split(|&b| is_sep_byte(b)).filter(|s| !s.is_empty()).count();
    if raw_segs > MAX_PATH_COMPONENTS {
        return Err(format!("overly deep relative path: {}", rel.display()));
    }
    let mut normals = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::RootDir | Component::Prefix(_) | Component::ParentDir => {
                return Err(format!("escape component rejected: {}", rel.display()));
            }
            Component::CurDir => {}
            Component::Normal(seg) => normals.push(seg.to_os_string()),
        }
    }
    if normals.is_empty() {
        return Err(format!("empty relative path: {}", rel.display()));
    }
    Ok(normals)
}

/// @outputs: 2
fn step_under_root(canon_root: &Path, cur: &mut PathBuf, deepest: &mut PathBuf, pending: &mut Vec<OsString>, seg: &OsStr) -> Result<(), String> {
    cur.push(seg);
    reject_symlink_strict(cur)?;
    match fs::symlink_metadata(&*cur) {
        Ok(_) => {
            let c = fs::canonicalize(&*cur).map_err(|e| format!("canonicalize failed ({}): {}", cur.display(), e))?;
            if !c.starts_with(canon_root) {
                return Err(format!("path escaped root: {}", cur.display()));
            }
            *deepest = c;
            pending.clear();
            Ok(())
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let parent_is_dir = fs::symlink_metadata(&*deepest).map(|m| m.file_type().is_dir()).unwrap_or(false);
            if !parent_is_dir {
                return Err(format!("parent path component is not a directory: {}", deepest.display()));
            }
            pending.push(seg.to_os_string());
            Ok(())
        }
        Err(e) => Err(format!("symlink_metadata failed fail-closed ({}): {}", cur.display(), e)),
    }
}

/// 將相對路徑解析至既有根目錄邊界內，阻斷空路徑、絕對路徑、`..`、沿途 symlink（含末段）與越界。
/// @outputs: 2
pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
    if root.as_os_str().is_empty() || has_nul_byte(root) {
        return Err("empty or NUL root rejected".to_string());
    }
    let canon_root = fs::canonicalize(root).map_err(|e| format!("canonicalize root failed: {}", e))?;
    if !canon_root.is_dir() {
        return Err(format!("root is not a directory: {}", root.display()));
    }
    let normals = validate_rel_components(rel)?;
    let mut cur = canon_root.clone();
    let mut deepest = canon_root.clone();
    let mut pending: Vec<OsString> = Vec::new();
    for seg in &normals {
        step_under_root(&canon_root, &mut cur, &mut deepest, &mut pending, seg)?;
    }
    let exists = pending.is_empty();
    let mut out = deepest;
    for seg in pending {
        out.push(seg);
    }
    if !out.starts_with(&canon_root) {
        return Err(format!("resolved path escaped root: {}", out.display()));
    }
    if has_trailing_dir_marker(rel) && exists {
        let meta = fs::symlink_metadata(&out).map_err(|e| format!("symlink_metadata failed fail-closed ({}): {}", out.display(), e))?;
        if !meta.file_type().is_dir() {
            return Err(format!("trailing directory marker on non-directory (ENOTDIR): {}", rel.display()));
        }
    }
    Ok(out)
}

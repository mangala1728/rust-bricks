// ## Map
// Role: msa/path_guard — POSIX 路徑與 Symlink 防護微積木之量測系統分析（MSA）零件。
// Inputs: 路徑切片、根目錄與相對路徑。
// Outputs: 參考實作結果、已知瑕疵挑戰件結果、20,000 筆隨機邊界路徑盲測。
// Invariants: 獨立於 src/path_guard.rs（不得 use rust_bricks::path_guard）；先過公開標準件才可量產品。
//
// @msa-standard-source: POSIX lstat(2) trailing-slash/dot resolution & Rust std::path::Component::ParentDir specification
// @msa-blind: strip_trailing_path_markers
// @msa-escape: multi-station
// @msa-station-cost: high

pub mod standard {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Component, Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        let mut out = PathBuf::new();
        for comp in path.components() {
            out.push(comp.as_os_str());
        }
        out
    }

    pub fn has_parent_dir(path: &Path) -> bool {
        path.components().any(|c| matches!(c, Component::ParentDir))
    }

    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        if path.as_os_str().is_empty() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err("empty or NUL path".to_string());
        }
        let target = strip_trailing_path_markers(path);
        if target.as_os_str().is_empty() || has_parent_dir(&target) {
            return Err("invalid or parent component".to_string());
        }
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => Err("symlink rejected".to_string()),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("lstat error: {e}")),
        }
    }

    fn is_sep_byte(b: u8) -> bool {
        b.is_ascii() && std::path::is_separator(char::from(b))
    }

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

    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        if root.as_os_str().is_empty() || root.as_os_str().as_encoded_bytes().contains(&0) {
            return Err("invalid root".to_string());
        }
        if rel.as_os_str().is_empty()
            || rel.as_os_str().as_encoded_bytes().contains(&0)
            || rel.is_absolute()
        {
            return Err("invalid rel".to_string());
        }
        let canon_root = fs::canonicalize(root).map_err(|e| format!("canon root: {e}"))?;
        if !canon_root.is_dir() {
            return Err("root not dir".to_string());
        }
        let raw_segs = rel.as_os_str().as_encoded_bytes().split(|&b| is_sep_byte(b)).filter(|s| !s.is_empty()).count();
        if raw_segs > 256 {
            return Err("too many components".to_string());
        }
        let mut normals = Vec::new();
        for comp in rel.components() {
            match comp {
                Component::RootDir | Component::Prefix(_) | Component::ParentDir => {
                    return Err("escape component".to_string());
                }
                Component::CurDir => {}
                Component::Normal(s) => normals.push(s.to_os_string()),
            }
        }
        if normals.is_empty() {
            return Err("empty rel".to_string());
        }
        let mut cur = canon_root.clone();
        let mut deepest = canon_root.clone();
        let mut pending = Vec::new();
        for seg in normals {
            cur.push(&seg);
            reject_symlink_strict(&cur)?;
            match fs::symlink_metadata(&cur) {
                Ok(_) => {
                    let c = fs::canonicalize(&cur).map_err(|e| format!("canon: {e}"))?;
                    if !c.starts_with(&canon_root) {
                        return Err("escaped root".to_string());
                    }
                    deepest = c;
                    pending.clear();
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    let parent_is_dir = fs::symlink_metadata(&deepest).map(|m| m.file_type().is_dir()).unwrap_or(false);
                    if !parent_is_dir {
                        return Err("parent not dir".to_string());
                    }
                    pending.push(seg);
                }
                Err(e) => return Err(format!("lstat: {e}")),
            }
        }
        let exists = pending.is_empty();
        let mut out = deepest;
        for seg in pending {
            out.push(seg);
        }
        if !out.starts_with(&canon_root) {
            return Err("escaped root".to_string());
        }
        if has_trailing_dir_marker(rel) && exists {
            let meta = fs::symlink_metadata(&out).map_err(|e| format!("lstat: {e}"))?;
            if !meta.file_type().is_dir() {
                return Err("not a directory".to_string());
            }
        }
        Ok(out)
    }
}

/// 挑戰件 1：使用字串 `.contains("..")` 檢查穿越，誤殺合法檔名 `shot01..v2.mp4`
pub mod challenge_naive_contains_dotdot {
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        path.to_string_lossy().contains("..")
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        super::standard::reject_symlink_strict(path)
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 2：只剝除尾端 `/` 未剝除 `/.`，無法攔截 `/tmp/sym/.` symlink
pub mod challenge_no_trailing_dot_strip {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        let s = path.to_string_lossy();
        let trimmed = s.trim_end_matches('/');
        if trimmed.is_empty() && s.starts_with('/') {
            PathBuf::from("/")
        } else {
            PathBuf::from(trimmed)
        }
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        let target = strip_trailing_path_markers(path);
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => Err("symlink".to_string()),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{e}")),
        }
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 3：剝除尾端 `/` 時未保留根目錄 `"/"` 與 `"."`
pub mod challenge_strips_root_to_empty {
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        let s = path.to_string_lossy();
        PathBuf::from(s.trim_end_matches(|c| c == '/' || c == '.'))
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        super::standard::reject_symlink_strict(path)
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 4：`resolve_under_root` 未拒絕空路徑 `""` 或單一 `"."`
pub mod challenge_accepts_empty_and_dot_rel {
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        super::standard::reject_symlink_strict(path)
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        if rel.as_os_str().is_empty() || rel == Path::new(".") {
            return Ok(root.to_path_buf());
        }
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 5：`reject_symlink_strict` 未拒絕空路徑或尾端 `..`
pub mod challenge_accepts_trailing_parent_in_symlink {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        let target = strip_trailing_path_markers(path);
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => Err("symlink".to_string()),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{e}")),
        }
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 6（紅隊彈殼 Shot 2）：只檢查尾端 `..`，放行中段 `/tmp/sym/../secret.txt`
pub mod challenge_only_trailing_parent_check {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Component, Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        let target = strip_trailing_path_markers(path);
        if target.as_os_str().is_empty()
            || matches!(target.components().next_back(), Some(Component::ParentDir))
        {
            return Err("invalid trailing".to_string());
        }
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => Err("symlink".to_string()),
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{e}")),
        }
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 7（紅隊彈殼 Shot 4）：`resolve_under_root` 未檢查尾端 `/` 之目錄語義（`existing_file/` 誤回傳 `Ok`）
pub mod challenge_ignore_trailing_dir_marker {
    use std::fs;
    use std::path::{Component, Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        super::standard::reject_symlink_strict(path)
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        let canon = fs::canonicalize(root).map_err(|e| format!("{e}"))?;
        if rel.as_os_str().is_empty() || rel.is_absolute() || rel.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err("invalid rel".to_string());
        }
        let mut out = canon.clone();
        let mut count = 0usize;
        for c in rel.components() {
            if let Component::Normal(s) = c {
                out.push(s);
                count += 1;
            }
        }
        if count == 0 || !out.starts_with(&canon) {
            return Err("empty".to_string());
        }
        Ok(out)
    }
}

/// 挑戰件 8（Round 3 Shot 10）：`reject_symlink_strict` 完全忽略 `is_symlink()` 放行真實 symlink
pub mod challenge_ignores_is_symlink {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        if path.as_os_str().is_empty() || path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err("empty or NUL".to_string());
        }
        let target = strip_trailing_path_markers(path);
        if target.as_os_str().is_empty() || has_parent_dir(&target) {
            return Err("invalid".to_string());
        }
        match fs::symlink_metadata(&target) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{e}")),
        }
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        super::standard::resolve_under_root(root, rel)
    }
}

/// 挑戰件 9（Round 3 Shot 8）：`resolve_under_root` 未檢查 `raw_segs > 256`（放行 257 層）
pub mod challenge_missing_raw_segs_limit {
    use std::fs;
    use std::path::{Component, Path, PathBuf};

    pub fn strip_trailing_path_markers(path: &Path) -> PathBuf {
        super::standard::strip_trailing_path_markers(path)
    }
    pub fn has_parent_dir(path: &Path) -> bool {
        super::standard::has_parent_dir(path)
    }
    pub fn reject_symlink_strict(path: &Path) -> Result<(), String> {
        super::standard::reject_symlink_strict(path)
    }
    pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String> {
        if rel.as_os_str().is_empty() || rel.is_absolute() || has_parent_dir(rel) {
            return Err("invalid rel".to_string());
        }
        let canon = fs::canonicalize(root).map_err(|e| format!("{e}"))?;
        let mut out = canon.clone();
        for c in rel.components() {
            if let Component::Normal(s) = c {
                out.push(s);
            }
        }
        if out == canon {
            return Err("empty".to_string());
        }
        Ok(out)
    }
}

pub fn standard_parts_ok() -> bool {
    use std::ffi::OsStr;
    use std::path::{MAIN_SEPARATOR_STR, Path};
    let s1 = "/tmp/sym".replace('/', MAIN_SEPARATOR_STR);
    let s2 = "dir/a.".replace('/', MAIN_SEPARATOR_STR);
    standard::strip_trailing_path_markers(Path::new("/tmp/sym/")).as_os_str() == OsStr::new(&s1)
        && standard::strip_trailing_path_markers(Path::new("/tmp/sym/.")).as_os_str() == OsStr::new(&s1)
        && standard::strip_trailing_path_markers(Path::new("/.")).as_os_str() == OsStr::new(MAIN_SEPARATOR_STR)
        && standard::strip_trailing_path_markers(Path::new("dir/a.")).as_os_str() == OsStr::new(&s2)
        && !standard::has_parent_dir(Path::new("shot01..v2.mp4"))
        && standard::has_parent_dir(Path::new("a/../b"))
}

pub fn blind_check(
    candidate: fn(&std::path::Path) -> std::path::PathBuf,
    n: usize,
) -> (usize, usize) {
    use std::path::Path;
    const PREFIXES: [&str; 8] = ["", "/", "//", "./", "/tmp/", "dir/", "a/./b/", "a//b/"];
    const BODIES: [&str; 10] = [
        "sym", "shot01..v2.mp4", "a.", ".hidden", "..", ".", "sub/file", "動畫_01", "a\\b", "",
    ];
    const TAILS: [&str; 9] = ["", "/", "///", "/.", "/./", "/././", "/..", "//.", "\\"];
    let mut state: u64 = 0x517C_C1B7_2722_0A95;
    let mut mismatches = 0usize;
    for i in 0..n {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let p = PREFIXES[(state as usize) % PREFIXES.len()];
        let b = BODIES[((state >> 8) as usize) % BODIES.len()];
        let t = TAILS[((state >> 16) as usize) % TAILS.len()];
        let raw = format!("{p}{b}_{}/{t}", i % 97);
        let path = Path::new(&raw);
        if candidate(path).as_os_str() != standard::strip_trailing_path_markers(path).as_os_str() {
            mismatches += 1;
        }
    }
    (mismatches, n)
}

# 模組名稱: POSIX 路徑與 Symlink 嚴格防護微積木 (POSIX Path & Symlink Guard)

## 1. 目標定位
- 目標模組檔: `src/path_guard.rs`
- 目標測試檔: `tests/msa_path_guard.rs`、`tests/test_path_guard.rs`
- 功能簡述: 提供跨平台（POSIX 優先）之尾端冗餘路徑標記剝除（`/` 與 `/.`）、基於 `Component::ParentDir` 之目錄穿越檢測（不誤殺合法檔名 `shot01..v2.mp4`）、Fail-Closed 之 `lstat` symlink 拒絕器，以及將相對路徑解析至既有根目錄邊界內的 `resolve_under_root`。
- 歷史翻車對照: `collector_resync.rs` `symlink_metadata("/tmp/sym/")` 尾斜線繞過、`collector_core.rs` / `video_pipeline.rs` `.contains("..")` 誤殺 `shot01..v2.mp4`、`skill-health` symlink 迴圈與損壞 symlink。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: core/path_guard — POSIX 路徑與 Symlink 嚴格防護（剝尾端 `/` 與 `/.`、`Component::ParentDir` 檢查、越界解析）。
// Inputs: 根目錄與目標路徑切片 `&Path`。
// Outputs: 規範化路徑 `PathBuf`、穿越布林值、嚴格安全檢查結果 `Result<(), String>` 或 `Result<PathBuf, String>`。
// Invariants: 零外部依賴、零全域可變狀態、無遞迴、單一函式 <= 60 行、巢狀深度 <= 2、零 unproved unwrap/unsafe。

/// @outputs: 1
pub fn strip_trailing_path_markers(path: &Path) -> PathBuf;

/// @outputs: 2
pub fn has_parent_dir(path: &Path) -> bool;

/// @outputs: 2
pub fn reject_symlink_strict(path: &Path) -> Result<(), String>;

/// @outputs: 2
pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String>;
```

## 3. 演算法與邊界 (Domain Guards)
- `strip_trailing_path_markers(path)`:
  - 以 `path.components()` 重建 `PathBuf`，自然剝除尾端冗餘 `/` 與 `/.`（含 `/././`）；並遵循 `std::path::Path::components()` 語義（Linux/POSIX 上前導 `//` 與中段 `/./` 會被正規化）。
  - 保留根目錄 `"/"`、單一 `"."`、以及檔名內的 `.` / `..`（如 `dir/shot01..v2.mp4`、`dir/a.`、`dir/.hidden`）與 `dir/..`。
  - 全程以 `OsStr` / `Component` 操作，支援非 UTF-8 路徑。
- `has_parent_dir(path)`:
  - 僅檢查 `path.components().any(|c| matches!(c, Component::ParentDir))`。
  - `"shot01..v2.mp4"`、`"a/b..c/d"`、`"..hidden"` 必須回傳 `false`。
  - `".."`、`"../secret"`、`"a/../b"`、`"a/.."` 必須回傳 `true`。
- `reject_symlink_strict(path)`:
  - **Leaf-only `lstat`**：僅針對剝除尾端冗餘 `/` 與 `/.` 後的目標節點執行 `lstat`（不逐層回溯 `/` 至根目錄之系統 symlink，如 macOS `/var -> /private/var`）；若需阻斷中段 symlink，請使用 `resolve_under_root`。
  - 若路徑為空或含 NUL 位元組（`\0`），回傳 `Err`。
  - 先執行 `let target = strip_trailing_path_markers(path);`。
  - 若 `target` 為空或 `has_parent_dir(&target)`（任何位置含 `Component::ParentDir`，含 `/tmp/sym/../file`），回傳 `Err`。
  - 呼叫 `fs::symlink_metadata(&target)`：
    - `Ok(meta)` 且 `meta.file_type().is_symlink()` → `Err`（含指向檔案、目錄與懸空 symlink）。
    - `Ok(_)` → `Ok(())`。
    - `Err(e)` 且 `e.kind() == ErrorKind::NotFound` → `Ok(())`（不存在之一般路徑交由上層判斷）。
    - 其他 `Err(e)`（如 `ELOOP`、`PermissionDenied`、`NotADirectory`）→ `Err`（Fail-Closed）。
- `resolve_under_root(root, rel)`:
  - 若 `root` 為空或含 NUL 位元組，或 `canonicalize(root)` 失敗或非目錄，回傳 `Err`。
  - 若 `rel` 為空、含 NUL 位元組、為絕對路徑、含 `RootDir`/`Prefix`/`ParentDir`、總成分數（依平台 `std::path::is_separator` 分段，含 `CurDir`）超過 `256` 層，或剝除 `CurDir` 後為空（如 `"."` / `"./."`），回傳 `Err`。
  - 逐層推進 `cur.push(seg)`：每層先呼叫 `reject_symlink_strict(&cur)?`，再以 `symlink_metadata(&cur)` 確認存在性；若存在則 `canonicalize` 並確認 `starts_with(&canon_root)`，若 `NotFound` 則先確認 `deepest` 為目錄（避免 Windows `ERROR_PATH_NOT_FOUND` 穿過一般檔案）再暫存於 `pending`。
  - 若 `rel` 帶有尾端目錄標記（依平台 `std::path::is_separator`，含 `/`、Windows `\` 與 `/.`、`\.`）且目標已存在（`pending.is_empty()`），必須驗證 `fs::symlink_metadata(&out)` 為目錄（否則回傳 `Err`，防 `ENOTDIR` 混淆）；不存在之 `"new_dir/"` 維持允許。
  - 以最深既有祖先的 canonical 路徑接回 `pending`，再次驗證 `starts_with(&canon_root)` 後回傳 `Ok(out)`。

## 4. 已知非目標（Known Non-Goals）
- `reject_symlink_strict` 為 leaf-only `lstat`，僅檢查 symlink 狀態（不檢查尾端 `/` 之 `ENOTDIR`，亦不檢查中段祖先目錄或 `root` 自身是否為 symlink，避免在 `/var -> /private/var` 等系統環境誤殺）；若呼叫端要求阻斷中段 symlink 或 `ENOTDIR`，請改用 `resolve_under_root(root, rel)`（且必要時先對 `root` 呼叫 `reject_symlink_strict(root)?`）。
- `resolve_under_root` 在零依賴、零 `unsafe` 的純 `std` 約束下回傳 `PathBuf`（非 `openat`/`O_NOFOLLOW` 鎖定之檔案描述子），因此存在驗證與實際 I/O 間的 TOCTOU 窗口；亦允許合法但尚未建立的輸出檔案路徑（稽核等需存在性之呼叫端仍須額外檢查 `.is_file()`）。
- 本積木以 POSIX 為主；Windows NTFS Alternate Data Streams (`file:stream`)、保留裝置名稱 (`CON`, `NUL`, `COM1`) 及尾端點/空白別名 (`file.` / `file `) 非本積木範圍。

## 5. 確定性黃金值測試要求
```golden
// @source: POSIX trailing slash/dot stripping preserves root, single dot, filenames with dots, and parent marker (cross-platform MAIN_SEPARATOR_STR + raw OsStr comparison because Path::eq ignores trailing /.)
strip_trailing_path_markers(std::path::Path::new("/tmp/sym/")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("/tmp/sym///")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("/tmp/sym/.")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("/tmp/sym/././")).as_os_str() == std::ffi::OsStr::new(&"/tmp/sym".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("/")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR)
strip_trailing_path_markers(std::path::Path::new("/.")).as_os_str() == std::ffi::OsStr::new(std::path::MAIN_SEPARATOR_STR)
strip_trailing_path_markers(std::path::Path::new(".")).as_os_str() == std::ffi::OsStr::new(".")
strip_trailing_path_markers(std::path::Path::new("./")).as_os_str() == std::ffi::OsStr::new(".")
strip_trailing_path_markers(std::path::Path::new("sym/.")).as_os_str() == std::ffi::OsStr::new("sym")
strip_trailing_path_markers(std::path::Path::new("dir/shot01..v2.mp4")).as_os_str() == std::ffi::OsStr::new(&"dir/shot01..v2.mp4".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("dir/a.")).as_os_str() == std::ffi::OsStr::new(&"dir/a.".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("dir/.hidden")).as_os_str() == std::ffi::OsStr::new(&"dir/.hidden".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("dir/..")).as_os_str() == std::ffi::OsStr::new(&"dir/..".replace('/', std::path::MAIN_SEPARATOR_STR))
strip_trailing_path_markers(std::path::Path::new("")).as_os_str() == std::ffi::OsStr::new("")
// @source: Rust std::path::Component::ParentDir semantics (no false positive on shot01..v2.mp4)
has_parent_dir(std::path::Path::new("shot01..v2.mp4")) == false
has_parent_dir(std::path::Path::new("a/b..c/d")) == false
has_parent_dir(std::path::Path::new("..hidden")) == false
has_parent_dir(std::path::Path::new("")) == false
has_parent_dir(std::path::Path::new("..")) == true
has_parent_dir(std::path::Path::new("../secret")) == true
has_parent_dir(std::path::Path::new("a/../b")) == true
has_parent_dir(std::path::Path::new("a/..")) == true
// @source: reject_symlink_strict fail-closed boundary guards
reject_symlink_strict(std::path::Path::new("")).is_err()
reject_symlink_strict(std::path::Path::new("bad\0path")).is_err()
reject_symlink_strict(std::path::Path::new("..")).is_err()
reject_symlink_strict(std::path::Path::new("/tmp/sym/..")).is_err()
reject_symlink_strict(std::path::Path::new("/tmp/sym/../secret.txt")).is_err()
reject_symlink_strict(&std::env::temp_dir()).is_ok()
// @source: resolve_under_root rejects empty, dot, absolute, parent traversal, raw_segs > 256; accepts raw_segs == 256 and dot-containing filename
resolve_under_root(&std::env::temp_dir(), std::path::Path::new("")).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new(".")).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new("/etc/passwd")).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new("../escape")).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(255)))).is_ok()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "a/".repeat(256)))).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new(&format!("{}ok.txt", "./".repeat(300)))).is_err()
resolve_under_root(&std::env::temp_dir(), std::path::Path::new("shot01..v2.mp4")).is_ok()
// @source: resolve_under_root enforces directory check for trailing / or /. (ENOTDIR) and nonexistent child under regular file (parent_is_dir)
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
_pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_slash_os)).is_err()
_pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new(&_pg_dot_os)).is_err()
_pg_dir_ok && _pg_wrote && resolve_under_root(&_pg_base, std::path::Path::new("shot01..v2.mp4/nonexistent_child.txt")).is_err()
// @source: Real POSIX symlink rejection (including trailing / and /. and dangling) via cross-platform Command ln -s
let _pg_sym_dir = _pg_base.join("sym_dir");
let _pg_sym_dang = _pg_base.join("sym_dangling");
let _pg_ln_ok = !cfg!(unix) || (std::process::Command::new("ln").arg("-s").arg(_pg_base.join("real")).arg(&_pg_sym_dir).status().map(|s| s.success()).unwrap_or(false) && std::process::Command::new("ln").arg("-s").arg(_pg_base.join("missing")).arg(&_pg_sym_dang).status().map(|s| s.success()).unwrap_or(false));
let mut _pg_sym_slash = _pg_sym_dir.clone().into_os_string();
_pg_sym_slash.push("/");
let mut _pg_sym_dot = _pg_sym_dir.clone().into_os_string();
_pg_sym_dot.push("/.");
!cfg!(unix) || (_pg_ln_ok && reject_symlink_strict(&_pg_sym_dir).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_slash)).is_err() && reject_symlink_strict(std::path::Path::new(&_pg_sym_dot)).is_err() && reject_symlink_strict(&_pg_sym_dang).is_err() && resolve_under_root(&_pg_base, std::path::Path::new("sym_dir/child.txt")).is_err())
let _ = std::fs::remove_dir_all(&_pg_base);
```

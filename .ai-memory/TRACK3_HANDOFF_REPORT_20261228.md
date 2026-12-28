# Track 3（`rust-bricks`）完工歸檔報告：`path_guard` + `token_policy`

- **歸檔時間**：2026-12-28
- **來源對話窗**：Track 3 執行窗（[conversation](conversation://b51ff15c-4999-4635-bd03-799e5fd4dfe5)）
- **狀態總覽**：**`PASS / CONVERGED`**（4 輪正交紅隊收斂、`P0/P1/P2 = 0`、`poteto-arbiter` 裁決通過、機械收據齊備）
- **守則確認**：
  - 本報告歸檔於 `rust-bricks/.ai-memory/`，嚴守不修改 `全域工作流原始碼庫/` 與 `影音與工程AI開發工作流/` 之邊界。
  - 未執行 `git push`。
  - 既有未提交檔案及 Track 2 新增之 `js_dom_xss_scan.rs` 均維持不動。

---

## 一、新增積木檔案與公開函式簽章

### 1. `path_guard`（POSIX 路徑與 Symlink 嚴格防護）
- **實作**：[src/path_guard.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/src/path_guard.rs)
- **規格**：[specs/path_guard.md](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/specs/path_guard.md)
- **量具**：[msa/path_guard.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/msa/path_guard.rs)（獨立於 `src/`）
- **測試**：[tests/test_path_guard.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/test_path_guard.rs)、[tests/golden_path_guard.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/golden_path_guard.rs)、[tests/msa_path_guard.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/msa_path_guard.rs)
- **公開函式簽章（4 個）**：
  ```rust
  pub fn strip_trailing_path_markers(path: &Path) -> PathBuf
  pub fn has_parent_dir(path: &Path) -> bool
  pub fn reject_symlink_strict(path: &Path) -> Result<(), String>
  pub fn resolve_under_root(root: &Path, rel: &Path) -> Result<PathBuf, String>
  ```

### 2. `token_policy`（Unicode 反繞過與防 Scunthorpe 詞彙政策）
- **實作**：[src/token_policy.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/src/token_policy.rs)
- **規格**：[specs/token_policy.md](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/specs/token_policy.md)
- **量具**：[msa/token_policy.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/msa/token_policy.rs)（獨立於 `src/`）
- **測試**：[tests/test_token_policy.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/test_token_policy.rs)、[tests/golden_token_policy.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/golden_token_policy.rs)、[tests/msa_token_policy.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/tests/msa_token_policy.rs)
- **公開函式簽章（5 個）**：
  ```rust
  pub fn strip_invisibles_and_combining(s: &str) -> String
  pub fn collapse_alnum_lower(s: &str) -> String
  pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str>
  pub fn match_policy_token(collapsed_token: &str, exact_short: &[&str], substr_long: &[&str]) -> Option<String>
  pub fn scan_text_policy(text: &str, exemptions: &[&str], exact_short: &[&str], substr_long: &[&str]) -> Option<String>
  ```

### 3. 匯出與獨立校準器
- [src/lib.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/src/lib.rs)：按字母順序匯出 `pub mod path_guard;` 與 `pub mod token_policy;`。
- [src/bin/track3_msa_runner.rs](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/src/bin/track3_msa_runner.rs)：純 Rust MSA 校準器（支援 `--mutate`，嚴格 `fp == 0 && fn == 0` 與 6 項單點突變殺傷）。

---

## 二、`CATALOG` 更新狀態

- Track 3 完工時為 `1272` 函式；其後 Track 2 併入 `js_dom_xss_scan` 並重跑索引，目前現況（已核對）：
  - `total_functions`: **`1275`**
  - [CATALOG.json](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/CATALOG.json)：`path_guard`（L5231）、`token_policy`（L7325）、`js_dom_xss_scan`（L4490）
  - [CATALOG.yaml](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/CATALOG.yaml)：`path_guard`（L4993）、`token_policy`（L7037）、`js_dom_xss_scan`（L4287）

---

## 三、驗證指標彙總

| 檢查項目 | 結果 |
| :--- | :--- |
| `cargo run -- guard --strict` | `src/path_guard.rs`、`src/token_policy.rs`、`src/bin/track3_msa_runner.rs` 全數 **PASS** |
| `rust-lint.py`（3 檔） | **0 個錯誤**、0 個警告、1 個自證提問（`Q-RUST-SYMLINK-ORDER`：`src/path_guard.rs:54` 前置已執行 `strip_trailing_path_markers`） |
| `cargo run -- farm-golden` | `72` 模組、`543` 個黃金斷言同步（`golden_path_guard`、`golden_token_policy` **PASS**） |
| `cargo run -- msa` | `path_guard`：🟢 量具合格／🟢 產品允收／挑戰件 **9/9**／盲測 `0/20000`<br>`token_policy`：🟢 量具合格／🟢 產品允收／挑戰件 **11/11**／盲測 `0/20000` |
| `track3_msa_runner` | `TP=34/34 TN=13/13 FP=0 FN=0` · `Recall=100.0% [89.8%,100.0%]` · `Precision=100.0% [89.8%,100.0%]` · `Repeatability=1.00` |
| `track3_msa_runner --mutate` | `Single-fault mutants killed=6/6 | Baseline ok=true (TP=34/34 TN=13/13 FP=0 FN=0)` |
| `cargo test` | 全倉通過（Track 3 相關 6 支測試：`test_path_guard` 5/5、`test_token_policy` 5/5、`golden_*` PASS、`msa_*` PASS） |

---

## 四、四輪正交紅隊收斂表與機械收據

- **Lineage**：`track3-path-token` / **Scope**：`path_guard_token_policy`
- **機械收據**：[track3-path-token.tsv](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/.ai-memory/redteam-lineages/track3-path-token.tsv) 與 [redteam-receipts.tsv](file:///home/mangala/Agent%20Use/%E7%A8%8B%E5%BC%8F%E8%88%87Rust%E9%96%8B%E7%99%BC/rust-bricks/.ai-memory/redteam-receipts.tsv)
- **`agy-kit redteam-check`**：`ok: true`、`total_receipts: 8`、`matching_receipts: 8`（4 FIRED + 4 PASS）、最新判決 **`PASS`**

| 輪次 | 正交軸 | 槍數 | 桶 ①（實質 P0–P2 已修＋彈殼入庫） | 桶 ②（P3） | 桶 ③（刻意權衡／非目標） | 桶 ④（誤報／已符規） | 裁判結論 |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **R1** | 軸 ① 核心邏輯／邊界 | 10 | **5**（`S2` 中段 `..`、`S4` 尾 `/` `ENOTDIR`、`S6` `tag:g-u-r-o` 字界折疊、`S8` 豁免詞長度降序、`S9` `U+E0020`/`E0100`/`180B`＋非空白控制符） | 2（`S5` `raw_segs` 上限順修、`S3` 文件明記） | 3（`S1`、`S7`、`S10`） | 0 | 修畢 PASS |
| **R2** | 軸 ② OS／POSIX／Unicode／編碼 | 10 | **5**（`R2S1` Windows `\`/`\.`、`R2S4` `NotFound` 前驗 `parent_is_dir`、`R2S6` `Default_Ignorable` `0x1BCA0..=1BCA3`/`0x1D173..=1D17A`/`0xFFF0..=FFF8`/`0xE0000..=E0FFF`、`R2S7a` `U+200A` Hair Space、`R2S8` 全形 ASCII `U+FF01..=FF5E` 折疊） | 1（`R2S2` POSIX `is_sep_byte` 順修，`a\b/`×130 放行） | 3.5（`S5`、`S7b` `U+00A0`/`U+3000`、`S9`、`S10`） | 1（`S3`） | 修畢 PASS |
| **R3** | 軸 ③ MSA 量具／`--mutate`／跨平台 | 10 | **7**（嚴格 `fp==0 && fn==0`、拆開 `&&` 合併列、精確比對規則名、拆測 `ｇｕｒｏ`/`ｄｅ＿ｃａｐｉｔａｔｉｏｎ`/`ｌｏｗ＿ｇｏｒｅ`、6 項單點突變殺傷、`MAIN_SEPARATOR_STR` 跨平台、`OsString`＋`Drop` 清理、`ln -s` 真實 symlink golden＋`challenge_ignores_is_symlink`/`challenge_missing_raw_segs_limit`、程序化 20k 盲測） | 3 | 3（`msa.rs` 單函式指標限制、Windows 無權建 symlink） | 0 | 修畢 PASS（產品碼 0 缺陷） |
| **R4** | 軸 ④ 大修後無引導自由盲打 | 9 | **0（`P0/P1/P2 == 0`）** | 4（皆 Fail-Closed 長尾：`gore_safe_extra_long`、`U+070F`、`U+2800`、`U+2010`） | 3（ASCII 英數 `\b` `1g-u-r-o`、`de_low_gore_capitation`、leaf-only `reject_symlink_strict` Windows 差異） | 2（`gurology` 實測 `None`、`C:.`） | **CONVERGED PASS** |

---

## 五、與 `ai-harness-rs` / `rust-supervisor` 對接注意事項與 `Known Non-Goals`

1. **`reject_symlink_strict` 為 leaf-only `lstat`**：若需阻斷中段目錄 symlink（如 `sym_dir/child`）或跨平台 `ENOTDIR`（含 Windows），請一律改呼叫 `resolve_under_root(root, rel)`（若連 `root` 本身也不得為 symlink，先對 `root` 單獨呼叫 `reject_symlink_strict(root)?`）。
2. **`resolve_under_root` 允許尚未建立的合法輸出路徑**：會 canonicalize 最深既有祖先並驗證 `parent_is_dir`；目標已存在又帶尾端分隔符／`/.`（`\.`）時擋下 `ENOTDIR`。稽核既有檔案（如 `collector_core.rs`）仍須額外保留 `.is_file()` 檢查。
3. **`token_policy::scan_text_policy` 不做跨空白多詞片語比對**（防 `"go really fast"` 誤殺）：`collector_core.rs` 的多詞片語（`"body horror"`、`"bull riding"`、`"animal cruelty"`）請對 `split_exempt_segments` 回傳切片比對。
4. **全形 ASCII 與空白界線**：全形 ASCII（`U+FF01..=FF5E`）於 `collapse_alnum_lower` 與 `scan_text_policy` 折疊（`strip_invisibles_and_combining` 維持不折疊）；僅剝極窄 `U+200A` Hair Space，保留 `U+00A0` NBSP 與 `U+3000` 全形空白作為詞界防拼詞；CJK 相鄰（`日本語gore`）刻意攔截。
5. **`Known Non-Goals`**：預組合 NFC 拉丁重音（如 `ó`）與西里爾/希臘同形異碼字；純 `std` 零 `unsafe` 回傳 `PathBuf`（無 `openat`/`O_NOFOLLOW` fd 釘選，存在 TOCTOU 窗口）；Windows NTFS ADS / 保留裝置名 / 尾端點空白別名；短詞 `[A-Za-z0-9]` 字界（保護 ID／雜湊不誤殺，若需無條件攔截請列 `substr_long`）；罕見 `Cf`/`So`/非 ASCII 破折號（`U+070F`、`U+2800`、`U+2010`）與重疊豁免詞均採 Fail-Closed。
6. **引入方式**：`rust-bricks` 為零外部依賴純 `std`，`ai-harness-rs` 與 `rust-supervisor` 可直接以 local path 依賴或 drop-in 鏡像兩支 `.rs`。

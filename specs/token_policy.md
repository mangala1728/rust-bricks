# 模組名稱: Unicode 反繞過與防 Scunthorpe 詞彙政策微積木 (Unicode Anti-Bypass & Token Policy)

## 1. 目標定位
- 目標模組檔: `src/token_policy.rs`
- 目標測試檔: `tests/msa_token_policy.rs`、`tests/test_token_policy.rs`
- 功能簡述: 剝除零寬字元與常見組合附標（`U+034F`、`U+0300..=036F` 等）、以豁免詞切段取代 `.replace`（杜絕拼詞漏洞如 `"golow_gorere"` 拼出 `"gore"`），並提供「短詞精準比對（防 Scunthorpe 誤殺 `toguro`）／長詞子字串比對（攔截 `de_capitation`、`body-horror`）」之純函式詞彙政策核心。
- 歷史翻車對照: `collector_core.rs` `g\u{0301}ore` / `de\u{034f}capitation` 繞過、`.replace("low_gore","")` 拼出 `"gore"`、`g-u-r-o` / `de_capitation` 分隔符繞過、以及子字串 `guro` 誤殺 3 支《幽遊白書》基準片（`toguro`）。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: core/token_policy — Unicode 隱形/組合附標剝除、豁免詞切段防拼詞、防 Scunthorpe 短詞精準/長詞子字串政策比對。
// Inputs: 待檢查字串切片、豁免詞清單、短詞精準名單、長詞子字串名單。
// Outputs: 消毒後字串、折疊詞元、未豁免切片清單、命中規則字串 `Option<String>`。
// Invariants: 零外部依賴、零全域可變狀態、無遞迴、單一函式 <= 60 行、巢狀深度 <= 2、零 unproved unwrap/unsafe。

/// @outputs: 1
pub fn strip_invisibles_and_combining(s: &str) -> String;

/// @outputs: 1
pub fn collapse_alnum_lower(s: &str) -> String;

/// @outputs: 2
pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str>;

/// @outputs: 2
pub fn match_policy_token(collapsed_token: &str, exact_short: &[&str], substr_long: &[&str]) -> Option<String>;

/// @outputs: 2
pub fn scan_text_policy(text: &str, exemptions: &[&str], exact_short: &[&str], substr_long: &[&str]) -> Option<String>;
```

## 3. 演算法與邊界 (Domain Guards)
- `strip_invisibles_and_combining(s)`:
  - 移除不可見／控制／格式（`Default_Ignorable_Code_Point`）、極窄不可見空格 `U+200A` 與常見組合附標字元（**不做**全形折疊，保留一般空白詞界如 `U+00A0`、`U+2009`、`U+202F`、`U+205F`、`U+3000`）：
    - `U+0000..=0x0008`、`U+000E..=0x001F`、`U+007F..=0x0084`、`U+0086..=0x009F`（非空白 C0/C1 控制字元，保留 `\t \n \x0B \x0C \r \u{0085}`）
    - `U+00AD` (SHY)、`U+034F` (CGJ)、`U+061C` (ALM)、`U+115F..=1160`、`U+17B4..=17B5`、`U+180B..=180F` (Mongolian FVS/MVS)、`U+1BCA0..=1BCA3` (Shorthand Format Controls)
    - `U+200A` (Hair Space)、`U+200B..=200F` (ZWSP/ZWNJ/ZWJ/LRM/RLM)、`U+202A..=202E` (BiDi overrides)、`U+2060..=206F` (WJ/invisible math)
    - `U+3164` (Hangul Filler)、`U+FFA0`、`U+FEFF` (BOM)、`U+FE00..=FE0F` (Variation Selectors)、`U+FFF0..=FFFB`
    - `U+1D173..=1D17A` (Musical Symbol Format Controls)、`U+E0000..=E0FFF` (Unicode Tags & Variation Selectors Supplement)
    - `U+0300..=036F`、`U+1AB0..=1AFF`、`U+1DC0..=1DFF`、`U+20D0..=20FF`、`U+FE20..=FE2F` (Combining Diacritical Marks)
- `collapse_alnum_lower(s)`:
  - 先執行 `strip_invisibles_and_combining(s)` 並將全形 ASCII（`U+FF01..=FF5E`）折疊至對應半形（`0x21..=0x7E`），僅保留 `c.is_ascii_alphanumeric()` 並轉小寫（`to_ascii_lowercase()`），因此 `"g-u-r-o"` / `"g\u{0301}ore"` / `"ｇｕｒｏ"` / `"de_capitation"` 分別折疊為 `"guro"` / `"gore"` / `"guro"` / `"decapitation"`。
- `split_exempt_segments(cleaned_lower, exemptions)`:
  - 空輸入回傳空 `Vec`。
  - 跳過空字串豁免詞 `""`（防無限/異常切段），並以穩定長度降序（longest-first）排列豁免詞後依序執行 `.split(ex)` 並過濾空段，避免短豁免詞提前切碎長豁免詞（如 `"very_low_gore_clip"` 配 `["low_gore", "very_low_gore"]`）；**嚴禁使用 `.replace`**，避免 `"golow_gorere"` 跨詞拼成 `"gore"`。
- `match_policy_token(collapsed_token, exact_short, substr_long)`:
  - 先以 `collapse_alnum_lower` 正規化 `collapsed_token`（呼叫端直接餵入 `"g-u-r-o"` 或 `"g\u{0301}ore"` 亦能正確防護）；若空則回傳 `None`。
  - `exact_short`：跳過正規化後為空之規則，僅當 `norm_tok == norm_pat` 時回傳 `Some(pat.to_string())`（`"toguro"` 不得誤中 `"guro"`）。
  - `substr_long`：跳過正規化後為空之規則，當 `norm_tok.contains(&norm_pat)` 時回傳 `Some(pat.to_string())`（`"de_capitation"` / `"body-horror"` 必攔截）。
- `scan_text_policy(text, exemptions, exact_short, substr_long)`:
  - 先執行 `strip_invisibles_and_combining` → 全形 ASCII 折疊 → `to_ascii_lowercase()`（豁免詞同步處理）後呼叫 `split_exempt_segments`。
  - 對每個片段按空白切詞；在每個空白詞元內收集 ASCII 英數字及其原始位元組索引 `(collapsed, orig_idx)`，對 `exact_short` 做具字界檢查之折疊比對（命中位置前後原始字元皆不得為 ASCII 英數），可同時擋下 `"tag:g-u-r-o"`、`"tag:g.u.r.o"`、`"action_g-u-r-o_clip"`、`"日本語gore"` 並放行 `"toguro"`、`"ｔｏｇｕｒｏ"`、`"gorgeous"`、`"go really fast"`；對 `substr_long` 做 `collapsed.contains(&norm_pat)`。

## 4. 已知非目標（Known Non-Goals）
- 不處理預組合 NFC 拉丁重音字母（如 `ó`，含 NFD/NFC 豁免詞不等價與 `"tögore"` 等歐文相鄰邊界）、非拉丁組合附標（於 `strip_invisibles_and_combining` 內）與西里爾/希臘同形異碼字（homoglyphs）。
- 保留一般可見 Unicode 空白字元（`U+00A0` NBSP、`U+2009` Thin Space、`U+202F`、`U+205F`、`U+3000`）作為詞界，避免誤將 `"go\u{00a0}re"` / `"go\u{3000}re"` 拼接。
- 折疊分隔符（`_`、`-`）使 `"go_re"` 與 `"ro-deo"` / `"de_capitation"` 在單詞層級數學上不可區分；合法含分隔符之白名單詞彙應列入 `exemptions`。
- 不做跨空白多詞片語（如 `"body horror"`、`"bull riding"`、`"animal cruelty"`）比對；呼叫端應直接對 `split_exempt_segments` 回傳之切片自行檢查片語。

## 5. 確定性黃金值測試要求
```golden
// @source: Unicode invisible/combining mark stripping (CGJ 0x034F, ZWSP, WJ, BOM, SHY, diacritics)
strip_invisibles_and_combining("g\u{0301}ore") == "gore"
strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation"
strip_invisibles_and_combining("g\u{200b}u\u{2060}r\u{feff}o") == "guro"
strip_invisibles_and_combining("g\u{00ad}ore") == "gore"
strip_invisibles_and_combining("g\u{1ab0}\u{1dc0}\u{20d0}\u{fe20}\u{fe0f}ore") == "gore"
strip_invisibles_and_combining("g\u{e0020}o\u{e0100}r\u{180b}e") == "gore"
strip_invisibles_and_combining("g\u{0007}o\u{3164}re") == "gore"
strip_invisibles_and_combining("g\u{1bca0}o\u{e0002}r\u{1d173}e\u{fff0}") == "gore"
strip_invisibles_and_combining("ｇｕｒｏ") == "ｇｕｒｏ"
strip_invisibles_and_combining("g\u{200a}ore") == "gore"
strip_invisibles_and_combining("toguro") == "toguro"
// @source: Exempt splitting prevents cross-token splicing, sorts longest-first, and ignores empty exemptions
split_exempt_segments("golow_gorere", &["low_gore", "no_gore"]) == vec!["go", "re"]
split_exempt_segments("low_gore", &["low_gore"]) == Vec::<&str>::new()
split_exempt_segments("low_low_goregore", &["low_gore"]) == vec!["low_", "gore"]
split_exempt_segments("very_low_gore_clip", &["low_gore", "very_low_gore"]) == vec!["_clip"]
split_exempt_segments("gore", &[""]) == vec!["gore"]
// @source: Anti-Scunthorpe exact match for short tokens and substring match for long tokens
match_policy_token("toguro", &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None
match_policy_token("g-u-r-o", &["guro", "gore"], &[]) == Some("guro".to_string())
match_policy_token("g\u{0301}ore", &["guro", "gore"], &[]) == Some("gore".to_string())
match_policy_token("de_capitation", &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string())
match_policy_token("de\u{034f}capitation", &[], &["decapitation"]) == Some("decapitation".to_string())
match_policy_token("body-horror", &[], &["body_horror"]) == Some("body_horror".to_string())
match_policy_token("ｇｕｒｏ", &["guro", "gore"], &[]) == Some("guro".to_string())
match_policy_token("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &["decapitation"]) == Some("decapitation".to_string())
match_policy_token("g\u{200a}ore", &["gore"], &[]) == Some("gore".to_string())
match_policy_token("g\u{1bca0}ore", &["gore"], &[]) == Some("gore".to_string())
match_policy_token("g\u{e0020}ore", &["gore"], &[]) == Some("gore".to_string())
match_policy_token("g\u{1d173}ore", &["gore"], &[]) == Some("gore".to_string())
match_policy_token("g\u{fff0}ore", &["gore"], &[]) == Some("gore".to_string())
match_policy_token("toguro", &[""], &[""]) == None
// @source: End-to-end scan_text_policy combining stripping, anti-splice exempt split, and anti-Scunthorpe matching
scan_text_policy("toguro", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation", "dismemberment", "body_horror"]) == None
scan_text_policy("golow_gorere", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None
scan_text_policy("go really fast", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None
scan_text_policy("low_gore action scene", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == None
scan_text_policy("action_gore_clip", &["low_gore", "no_gore"], &["guro", "gore"], &["decapitation"]) == Some("gore".to_string())
scan_text_policy("low_low_goregore", &["low_gore"], &["gore"], &[]) == Some("gore".to_string())
scan_text_policy("g\u{0301}ore", &["low_gore"], &["guro", "gore"], &[]) == Some("gore".to_string())
scan_text_policy("de\u{034f}capitation", &["low_gore"], &["guro", "gore"], &["decapitation"]) == Some("decapitation".to_string())
scan_text_policy("tag:g-u-r-o", &[], &["guro"], &[]) == Some("guro".to_string())
scan_text_policy("tag:g\u{e0020}ore", &[], &["gore"], &[]) == Some("gore".to_string())
scan_text_policy("very_low_gore_clip", &["low_gore", "very_low_gore"], &["very"], &[]) == None
scan_text_policy("ro-deo", &[], &["rodeo"], &[]) == Some("rodeo".to_string())
scan_text_policy("de_capitation", &[], &["guro"], &["decapitation"]) == Some("decapitation".to_string())
scan_text_policy("body-horror", &[], &[], &["body_horror"]) == Some("body_horror".to_string())
// @source: Round 2 Axis 2 promoted shells (Default_Ignorable U+1BCA0/E0002/1D173/FFF0, Hair Space U+200A vs NBSP/U+3000, Fullwidth ASCII)
scan_text_policy("low_g\u{1bca0}ore", &["low_gore"], &["gore"], &[]) == None
scan_text_policy("g\u{200a}o\u{200a}r\u{200a}e", &[], &["gore"], &[]) == Some("gore".to_string())
scan_text_policy("go\u{00a0}re", &[], &["gore"], &[]) == None
scan_text_policy("go\u{3000}re", &[], &["gore"], &[]) == None
scan_text_policy("ｇｕｒｏ", &[], &["guro"], &[]) == Some("guro".to_string())
scan_text_policy("ｄｅ＿ｃａｐｉｔａｔｉｏｎ", &[], &[], &["decapitation"]) == Some("decapitation".to_string())
scan_text_policy("ｔｏｇｕｒｏ", &[], &["guro"], &[]) == None
scan_text_policy("ｌｏｗ＿ｇｏｒｅ", &["low_gore"], &["gore"], &[]) == None
scan_text_policy("日本語gore", &[], &["gore"], &[]) == Some("gore".to_string())
```

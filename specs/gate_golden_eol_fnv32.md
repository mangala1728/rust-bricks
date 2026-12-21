# 模組名稱: 黃金基準換行正規化雜湊 (Golden EOL-Normalized FNV-1a Hash)

## 1. 目標定位
- 目標模組檔: `src/gate_golden_eol_fnv32.rs`
- 目標測試檔: `tests/test_gate_golden_eol_fnv32.rs`
- 功能簡述: 黃金基準檔的換行正規化雜湊：先把 CRLF 與孤立 CR 一律正規化為 LF，再算 FNV-1a 32 位雜湊，使同一基準在 Windows/Ubuntu checkout 下雜湊一致。背景：2026-12-20 coding-workflow-Antigravity 以 LF 保留＋CRLF 正規化 SHA-256 修 golden baseline（445e333）；本磚為零依賴純函數版判定核心。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: FNV-1a 32 hash over EOL-normalized bytes (CRLF and lone CR become LF)
// Inputs: data: &[u8]
// Outputs: u32 FNV-1a hash (offset 2166136261, prime 16777619)
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 1
/// @domain: data length [0..1048576]
pub fn golden_eol_fnv32(data: &[u8]) -> u32;
```

## 3. 邊界與異常條件 (Domain Guards)
- 正規化規則固定：`\r\n` 視為單一 `\n`；孤立 `\r` 視為 `\n`；其餘位元組原樣。串流處理，禁止先複製整份緩衝再改（長度上限 1048576，超出仍須正確計算，不得 panic）。
- FNV-1a：h=2166136261；每位元組 h ^= b; h = h.wrapping_mul(16777619)。
- 空輸入回傳 offset basis 2166136261。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 同內容三種換行（LF/CRLF/CR）雜湊必須相等，且等於手算值——鑑別「只處理 CRLF、漏孤立 CR」的實作。
- 連續 CRLF CRLF 正規化為 LF LF，不得變成單一 LF——鑑別過度合併的實作。
- 空輸入、單字元、多行混合各一向量。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值以參考實作獨立驗算（FNV-1a 32，offset 2166136261，prime 16777619）：空=2166136261；"a"=3826002220；"a\n"=623167186；"a\nb"=686081808；"ab\ncd\n"=4155845815；"\n\n"=2274317941。

```golden
golden_eol_fnv32(b"") == 2166136261
golden_eol_fnv32(b"a") == 3826002220
golden_eol_fnv32(b"a\n") == 623167186
golden_eol_fnv32(b"a\r\n") == 623167186
golden_eol_fnv32(b"a\r") == 623167186
golden_eol_fnv32(b"a\rb") == 686081808
golden_eol_fnv32(b"a\r\nb") == 686081808
golden_eol_fnv32(b"ab\r\ncd\n") == 4155845815
golden_eol_fnv32(b"\r\n\r\n") == 2274317941
golden_eol_fnv32(b"\n\n") == 2274317941
```

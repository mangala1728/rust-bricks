# 模組名稱: 台灣大千注音音節位元打包與亂序組字狀態機 (ime_bopomofo_syllable_pack)

## 1. 目標定位
- 目標模組檔: `src/ime_bopomofo_syllable_pack.rs`
- 目標測試檔: `tests/test_ime_bopomofo_syllable_pack.rs`
- 對應專案: `mangala1728/tw-win2linux-kit`（Fedora KDE Wayland 台灣新注音輸入法引擎）
- 功能簡述: 提供零依賴、無配置之注音音節 `u16` 位元打包／解包編碼器，以及支援台灣新注音「亂序輸入自動歸位（覆寫同槽、不限先後順序）」之有限狀態更新函式。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- 位元配置（LSB 起共 14 bits，高位 2 bits 固定為 0）：
  - `initial`（聲母 ㄅ..ㄙ）：`0..=21`（0 表示無聲母），佔 bits `[9..14]`（左移 9 位）。
  - `medial`（介音 ㄧ/ㄨ/ㄩ）：`0..=3`（0 表示無介音），佔 bits `[7..9]`（左移 7 位）。
  - `final_rhyme`（韻母 ㄚ..ㄦ）：`0..=13`（0 表示無韻母），佔 bits `[3..7]`（左移 3 位）。
  - `tone`（聲調 0=未選, 1=一聲, 2=二聲, 3=三聲, 4=四聲, 5=輕聲）：`0..=5`，佔 bits `[0..3]`。
- 具名函式簽章：
  ```rust
  /// @outputs: 2
  /// @domain: initial [0..21]
  /// @domain: medial [0..3]
  /// @domain: final_rhyme [0..13]
  /// @domain: tone [0..5]
  pub fn bopomofo_pack(initial: u8, medial: u8, final_rhyme: u8, tone: u8) -> Option<u16>;

  /// @outputs: 2
  /// @domain: packed [0..16383]
  pub fn bopomofo_unpack(packed: u16) -> Option<(u8, u8, u8, u8)>;

  /// @outputs: 2
  /// @domain: current_packed [0..16383]
  /// @domain: slot_kind [0..3]
  /// @domain: value [0..21]
  pub fn bopomofo_apply_key(current_packed: u16, slot_kind: u8, value: u8) -> Option<u16>;
  ```
  - `slot_kind`: `0` = 替換聲母 (`initial`)，`1` = 替換介音 (`medial`)，`2` = 替換韻母 (`final_rhyme`)，`3` = 替換聲調 (`tone`)。
  - 若解包後的各欄位超出合法範圍（例如 `initial > 21`、`final_rhyme > 13`、`tone > 5`），`bopomofo_unpack` 與 `bopomofo_apply_key` 必須回傳 `None`。

## 3. 邊界與異常條件 (Domain Guards)
- 每個函式第一行實作定義域守衛：
  - `bopomofo_pack`: `if initial > 21 || medial > 3 || final_rhyme > 13 || tone > 5 { return None; }`
  - `bopomofo_unpack`: `if packed > 16_383 { return None; }`，且解出 4 欄位後須檢查 `initial <= 21 && final_rhyme <= 13 && tone <= 5`。
  - `bopomofo_apply_key`: `if current_packed > 16_383 || slot_kind > 3 || value > 21 { return None; }`，解包失敗或新欄位值超出該槽上限亦回傳 `None`。
- 單一函式長度嚴格 $\le 60$ 行，巢狀深度 $\le 2$，零遞迴、零 `static mut`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// 空音節恆等：全 0 打包為 0，解包為 (0, 0, 0, 0)
bopomofo_pack(0, 0, 0, 0) == Some(0)
bopomofo_unpack(0) == Some((0, 0, 0, 0))
// 精確位元偏移驗算：initial=1 (1<<9=512), medial=2 (2<<7=256), final=3 (3<<3=24), tone=4 -> 512+256+24+4 = 796
bopomofo_pack(1, 2, 3, 4) == Some(796)
bopomofo_unpack(796) == Some((1, 2, 3, 4))
// 亂序輸入自動歸位：先按韻母 3 -> 再按聲母 1 -> 再按介音 2 -> 再按聲調 4，結果必須精確等於 796
let s1 = bopomofo_apply_key(0, 2, 3).unwrap();
let s2 = bopomofo_apply_key(s1, 0, 1).unwrap();
let s3 = bopomofo_apply_key(s2, 1, 2).unwrap();
bopomofo_apply_key(s3, 3, 4) == Some(796)
// 覆寫同槽：把聲調 4 改為輕聲 5 -> 796 - 4 + 5 = 797
bopomofo_apply_key(796, 3, 5) == Some(797)
// 精確貼邊上界測試：initial=21 (10752), medial=3 (384), final=13 (104), tone=5 -> 11245
bopomofo_pack(21, 3, 13, 5) == Some(11_245)
bopomofo_unpack(11_245) == Some((21, 3, 13, 5))
bopomofo_apply_key(11_245, 0, 21) == Some(11_245)
bopomofo_apply_key(0, 3, 5) == Some(5)
// 非法邊界拒絕
bopomofo_pack(22, 0, 0, 0).is_none()
bopomofo_pack(0, 4, 0, 0).is_none()
bopomofo_pack(0, 0, 14, 0).is_none()
bopomofo_pack(0, 0, 0, 6).is_none()
bopomofo_unpack(16_384).is_none()
bopomofo_unpack(6).is_none()
bopomofo_apply_key(0, 4, 1).is_none()
bopomofo_apply_key(0, 1, 4).is_none()
```

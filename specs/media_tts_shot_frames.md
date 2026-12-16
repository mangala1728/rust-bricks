# 模組名稱: 旁白先行鏡頭幀數換算 (Narration-First Shot Frame Count)

## 1. 目標定位
- 目標模組檔: `src/media_tts_shot_frames.rs`
- 目標測試檔: `tests/test_media_tts_shot_frames.rs`
- 功能簡述: motion 旁白先行流程（劇本→TTS 時長→鏡頭時長）：由 TTS 旁白毫秒數加尾墊毫秒，換算鏡頭所需幀數，無條件進位確保旁白不被截斷。純整數運算。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: frames needed to cover TTS narration duration plus pad, ceiling
// Inputs: narration_ms: u32, fps: u32, pad_ms: u32
// Outputs: Option<u32> frame count >= 1
// Invariants: 0 external dependencies, integer math only, no recursion, no static mut

/// @outputs: 2
/// @domain: narration_ms [1..3600000]
/// @domain: fps [1..120]
/// @domain: pad_ms [0..10000]
pub fn tts_shot_frames(narration_ms: u32, fps: u32, pad_ms: u32) -> Option<u32>;
```

## 3. 邊界與異常條件 (Domain Guards)
- 任一參數超出 `@domain`（含 `narration_ms == 0`、`fps == 0`）第一行守衛回傳 `None`。
- 公式固定：`ceil((narration_ms + pad_ms) * fps / 1000)`，以 u64 運算：`((total_ms as u64 * fps as u64) + 999) / 1000`。
- 整除時不進位（恰好整秒不加幀）；多 1 毫秒即進位一幀。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 整除不進位與多 1ms 進位的鑑別案例。
- pad_ms 計入總時長後才進位。
- 非法邊界：narration_ms=0、fps=0、fps=121、pad_ms=10001 回傳 `None`。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：1000ms×30fps=30 幀整除；1001ms×30=30.03→31；(900+100)ms×30=30；(900+101)×30=30.03→31；107500ms×30=3225 整除。

```golden
tts_shot_frames(1000, 30, 0) == Some(30)
tts_shot_frames(1001, 30, 0) == Some(31)
tts_shot_frames(999, 30, 0) == Some(30)
tts_shot_frames(900, 30, 100) == Some(30)
tts_shot_frames(900, 30, 101) == Some(31)
tts_shot_frames(107500, 30, 0) == Some(3225)
tts_shot_frames(1, 24, 0) == Some(1)
tts_shot_frames(3600000, 120, 10000) == Some(433200)
tts_shot_frames(0, 30, 0).is_none()
tts_shot_frames(1000, 0, 0).is_none()
tts_shot_frames(1000, 121, 0).is_none()
tts_shot_frames(1000, 30, 10001).is_none()
tts_shot_frames(3600001, 30, 0).is_none()
```

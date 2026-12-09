# 模組名稱: DiT 影音生成影格與解析度對齊排程器 (media_dit_frame_planner)

## 1. 目標定位
- 目標模組檔: `src/media_dit_frame_planner.rs`
- 目標測試檔: `tests/test_media_dit_frame_planner.rs`
- 對應專案: `autovideo` / `linux-bhakti-lila`（ComfyUI LTX-2.5 / MiniMax-H3 本地影音生成管線）
- 功能簡述: 針對影片擴散 Transformer（LTX-2.5 要求 `8*k + 1` 影格與 `32px` 空間對齊、MiniMax-H3 等要求 `4*k + 1` 影格），提供零依賴、純整數之影格數向上/最近合法對齊、空間解析度對齊，以及長鏡頭多段重疊切分（Shot Chunk Count）排程計算。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- 具名函式簽章：
  ```rust
  /// @outputs: 2
  /// @domain: requested_frames [1..10000]
  /// @domain: stride [4..16]
  pub fn dit_align_frames_ceil(requested_frames: u32, stride: u32) -> Option<u32>;

  /// @outputs: 2
  /// @domain: width [64..4096]
  /// @domain: height [64..4096]
  /// @domain: align_px [8..128]
  pub fn dit_align_resolution_floor(width: u32, height: u32, align_px: u32) -> Option<(u32, u32)>;

  /// @outputs: 2
  /// @domain: total_frames [1..100000]
  /// @domain: chunk_frames [9..1025]
  /// @domain: overlap_frames [0..512]
  pub fn dit_plan_shot_chunks(
      total_frames: u32,
      chunk_frames: u32,
      overlap_frames: u32,
  ) -> Option<u32>;
  ```
  - `dit_align_frames_ceil(requested_frames, stride)`：
    - `stride` 必須為 `4`、`8` 或 `16`，否則回傳 `None`。
    - 找最小的 `k * stride + 1 >= requested_frames`：若 `requested_frames == 1` 回傳 `Some(1)`；否則 `k = (requested_frames - 1).div_ceil(stride)`，回傳 `Some(k * stride + 1)`。
  - `dit_align_resolution_floor(width, height, align_px)`：
    - `align_px` 必須是 2 的冪次（`align_px.is_power_of_two()`）且介於 `[8..=128]`，否則回傳 `None`。
    - 回傳 `Some(((width / align_px) * align_px, (height / align_px) * align_px))`。
  - `dit_plan_shot_chunks(total_frames, chunk_frames, overlap_frames)`：
    - 若 `overlap_frames >= chunk_frames` 回傳 `None`。
    - 若 `total_frames <= chunk_frames` 回傳 `Some(1)`；否則 `step = chunk_frames - overlap_frames`，回傳 `Some(1 + (total_frames - chunk_frames).div_ceil(step))`。

## 3. 邊界與異常條件 (Domain Guards)
- 每個函式第一行實作上述定義域守衛，超界即回傳 `None`。
- 單一函式長度嚴格 $\le 60$ 行，控制流巢狀深度 $\le 2$，禁止遞迴與 `static mut`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// LTX-2.5 (stride=8): 1 -> 1, 96 -> 97 (12*8+1), 97 -> 97, 98 -> 105 (13*8+1)
dit_align_frames_ceil(1, 8) == Some(1)
dit_align_frames_ceil(96, 8) == Some(97)
dit_align_frames_ceil(97, 8) == Some(97)
dit_align_frames_ceil(98, 8) == Some(105)
// MiniMax-H3 (stride=4): 24 -> 25 (6*4+1)
dit_align_frames_ceil(24, 4) == Some(25)
// 空間對齊 (32px): 1280x720 -> (1280, 704); 1920x1080 -> (1920, 1056)
dit_align_resolution_floor(1280, 720, 32) == Some((1280, 704))
dit_align_resolution_floor(1920, 1080, 32) == Some((1920, 1056))
// 多鏡重疊切分：總 250 格，每段 97 格，重疊 17 格 (step=80) -> 1 + ceil((250-97)/80) = 1 + ceil(153/80) = 3 段
dit_plan_shot_chunks(250, 97, 17) == Some(3)
dit_plan_shot_chunks(97, 97, 17) == Some(1)
// 貼邊上下界測試：requested_frames=10000 (stride=16), width/height=64..4096, align=8..128, total=1, chunk=9
dit_align_frames_ceil(10_000, 16) == Some(10_001)
dit_align_resolution_floor(64, 4096, 8) == Some((64, 4096))
dit_align_resolution_floor(4096, 128, 128) == Some((4096, 128))
dit_plan_shot_chunks(1, 9, 0) == Some(1)
// 非法邊界拒絕
dit_align_frames_ceil(0, 8).is_none()
dit_align_frames_ceil(24, 6).is_none()
dit_align_resolution_floor(1280, 720, 24).is_none()
dit_plan_shot_chunks(250, 97, 97).is_none()
```

# 模組名稱: Brother M370 刺繡針跡統計與繡框邊界檢核 (sew_embroidery_stitch_metrics)

## 1. 目標定位
- 目標模組檔: `src/sew_embroidery_stitch_metrics.rs`
- 目標測試檔: `tests/test_sew_embroidery_stitch_metrics.rs`
- 對應專案: `mangala1728/sew-embroidery-craft`（Brother M370 刺繡數位化與針跡品質門禁）
- 功能簡述: 針對 PES/DST 刺繡檔之 `0.1 mm` 整數相對座標序列（`(dx_01mm, dy_01mm, is_jump)`），以純整數計算總針數、總跳線次數（含大於門檻之自動剪線次數）、曼哈頓／近似歐氏總用線長度（`0.1 mm`），以及絕對座標是否超出繡框安全邊界（例如 Brother M370 標準 `100.0 x 100.0 mm` = `[-500..500]`）。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- 具名函式簽章：
  ```rust
  /// @outputs: 2
  /// @domain: hoop_half_w_01mm [50..2000]
  /// @domain: hoop_half_h_01mm [50..2000]
  /// @domain: trim_threshold_01mm [5..500]
  pub fn sew_embroidery_analyze(
      stitches: &[(i16, i16, bool)],
      hoop_half_w_01mm: i32,
      hoop_half_h_01mm: i32,
      trim_threshold_01mm: u32,
  ) -> Option<(u32, u32, u32, bool)>;
  ```
  - 回傳值 `Some((total_stitches, trim_jumps, total_thread_01mm, in_hoop))`：
    - `total_stitches: u32`：`stitches` 總筆數（`0..=200_000`）。
    - `trim_jumps: u32`：`is_jump == true` 且該步距離（向下取整之整數歐氏距離 `isqrt(dx^2 + dy^2)`）`>= trim_threshold_01mm` 之次數。
    - `total_thread_01mm: u32`：所有 `is_jump == false` 針步之整數歐氏距離 `isqrt(dx^2 + dy^2)` 飽和加總（單位 `0.1 mm`）。
    - `in_hoop: bool`：從 `(0, 0)` 出發逐步累加 `(x, y)`，所有針點皆滿足 `x.abs() <= hoop_half_w_01mm && y.abs() <= hoop_half_h_01mm` 時為 `true`，否則 `false`。

## 3. 邊界與異常條件 (Domain Guards)
- 函式第一行守衛：
  - `if hoop_half_w_01mm < 50 || hoop_half_w_01mm > 2000 || hoop_half_h_01mm < 50 || hoop_half_h_01mm > 2000 || trim_threshold_01mm < 5 || trim_threshold_01mm > 500 || stitches.len() > 200_000 { return None; }`
- 計算 `dx^2 + dy^2` 必須先轉為 `i64`（再轉 `u64`）避免 `i16`/`i32` 溢位；整數平方根使用 `u64::isqrt` 或無遞迴有界牛頓法/二分法，累加使用 `saturating_add`。
- 單一函式長度嚴格 $\le 60$ 行（NASA JPL 微積木原則），控制流巢狀深度 $\le 2$，禁止遞迴與 `static mut`。
- 嚴禁使用未附帶 `// @safety-proof:` 註解的 `.unwrap()`、`.expect()` 或 `panic!`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// 空序列：0 針、0 跳線、0 線長、在繡框內
sew_embroidery_analyze(&[], 500, 500, 20) == Some((0, 0, 0, true))
// 經典 3-4-5 直角針步：(30, 40) 距離 50 (5.0mm)，再跳線 (0, 20) 距離 20 >= 門檻 20 -> 1 次剪線，位置 (30, 60) 在 [-500..500] 內
sew_embroidery_analyze(&[(30, 40, false), (0, 20, true)], 500, 500, 20) == Some((2, 1, 50, true))
// 短跳線低於剪線門檻：(10, 0, true) 距離 10 < 20 -> 不計剪線也不計入用線長
sew_embroidery_analyze(&[(10, 0, true), (0, 15, false)], 500, 500, 20) == Some((2, 0, 15, true))
// 超出 100x100mm (半寬 500) 繡框：(300, 0) + (201, 0) = (501, 0) > 500 -> in_hoop = false
sew_embroidery_analyze(&[(300, 0, false), (201, 0, false)], 500, 500, 20) == Some((2, 0, 501, false))
// 負向繡框邊界剛好貼齊：(-500, -500) -> 距離 isqrt(500000) = 707，仍在框內
sew_embroidery_analyze(&[(-500, -500, false)], 500, 500, 20) == Some((1, 0, 707, true))
// 貼邊上下界測試：hoop=50, trim=5 與 hoop=2000, trim=500
sew_embroidery_analyze(&[(50, 50, true)], 50, 50, 5) == Some((1, 1, 0, true))
sew_embroidery_analyze(&[(300, 400, true)], 2000, 2000, 500) == Some((1, 1, 0, true))
// 非法邊界拒絕
sew_embroidery_analyze(&[], 49, 500, 20).is_none()
sew_embroidery_analyze(&[], 500, 2001, 20).is_none()
sew_embroidery_analyze(&[], 500, 500, 4).is_none()
sew_embroidery_analyze(&[], 500, 500, 501).is_none()
```

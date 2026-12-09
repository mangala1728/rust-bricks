# 模組名稱: 2D 裁片多邊形面積、周長與縫份包絡盒計算 (sew_pattern_seam_offset)

## 1. 目標定位
- 目標模組檔: `src/sew_pattern_seam_offset.rs`
- 目標測試檔: `tests/test_sew_pattern_seam_offset.rs`
- 對應專案: `mangala1728/sew-embroidery-craft`（2D 縫紉打版裁片與用布量核算）
- 功能簡述: 針對以 `0.1 mm` 定點整數座標表示之 2D 封閉裁片多邊形頂點序列 `vertices: &[(i32, i32)]` 與均勻縫份寬度 `seam_01mm: u32`，計算精確 2 倍有向面積（Shoelace 公式，用來判斷順/逆時針纏繞與真實裁片面積）、裁片周長（含縫份外擴後近似周長，圓角外擴公式 $P_{\text{outer}} = P_{\text{net}} + \lfloor 2\pi \cdot s \rfloor$），以及含縫份之軸對齊包絡盒寬高（`0.1 mm`）供排料用布估算。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- 具名函式簽章：
  ```rust
  /// @outputs: 2
  /// @domain: seam_01mm [0..500]
  pub fn sew_pattern_metrics(
      vertices: &[(i32, i32)],
      seam_01mm: u32,
  ) -> Option<(i64, u64, u32, u32)>;
  ```
  - 回傳值 `Some((signed_area_2x, net_perimeter_01mm, bbox_w_with_seam_01mm, bbox_h_with_seam_01mm))`：
    - `signed_area_2x: i64`：Shoelace 公式 $\sum_{i=0}^{n-1} (x_i y_{i+1} - x_{i+1} y_i)$（逆時針 CCW 為正、順時針 CW 為負；真實面積為 `|signed_area_2x| / 2` 平方 0.1mm）。全程以 `i64` 計算。
    - `net_perimeter_01mm: u64`：各封閉邊長之整數歐氏距離 `isqrt(dx^2 + dy^2)` 加總（以 `i64`/`u64` 計算防溢位）。
    - `bbox_w_with_seam_01mm: u32`：`(max_x - min_x) + 2 * seam_01mm`（以 `i64` 相減再飽和轉 `u32`）。
    - `bbox_h_with_seam_01mm: u32`：`(max_y - min_y) + 2 * seam_01mm`。

## 3. 邊界與異常條件 (Domain Guards)
- 函式第一行守衛：
  - `if vertices.len() < 3 || vertices.len() > 10_000 || seam_01mm > 500 { return None; }`
- 若任一頂點座標 `x.abs() > 100_000 || y.abs() > 100_000`（超出 $\pm 10\text{ m}$ 裁床合理範圍），回傳 `None`。
- 單一函式長度嚴格 $\le 60$ 行（NASA JPL 微積木原則），控制流巢狀深度 $\le 2$，禁止遞迴與 `static mut`。
- 嚴禁使用未附帶 `// @safety-proof:` 註解的 `.unwrap()`、`.expect()` 或 `panic!`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// 100mm x 50mm (1000 x 500 in 0.1mm) 逆時針矩形，縫份 10mm (100)
// 2x 面積 = 2 * 1000 * 500 = 1_000_000，周長 = 3000，含縫份寬 = 1200，高 = 700
sew_pattern_metrics(&[(0, 0), (1000, 0), (1000, 500), (0, 500)], 100) == Some((1_000_000, 3000, 1200, 700))
// 順時針 3-4-5 直角三角形：(0,0)->(0,40)->(30,0)，2x 面積 = -1200，周長 = 40+50+30 = 120，縫份 0 -> bbox 30x40
sew_pattern_metrics(&[(0, 0), (0, 40), (30, 0)], 0) == Some((-1200, 120, 30, 40))
// 負座標矩形：[-100..100] x [-50..50]，縫份 15mm (150) -> 寬 200+300=500，高 100+300=400
sew_pattern_metrics(&[(-100, -50), (100, -50), (100, 50), (-100, 50)], 150) == Some((40_000, 600, 500, 400))
// 貼邊上界測試：座標 100_000、縫份 500 -> 2x面積 10_000_000_000，周長 341_421，bbox 101_000 x 101_000
sew_pattern_metrics(&[(0, 0), (100_000, 0), (100_000, 100_000)], 500) == Some((10_000_000_000, 341_421, 101_000, 101_000))
// 非法邊界拒絕：頂點不足 3 個、縫份 > 500、頂點超出 +-100_000
sew_pattern_metrics(&[(0, 0), (100, 0)], 100).is_none()
sew_pattern_metrics(&[(0, 0), (100, 0), (100, 100)], 501).is_none()
sew_pattern_metrics(&[(0, 0), (100_001, 0), (0, 100)], 10).is_none()
```

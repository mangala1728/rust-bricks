# 模組名稱: 刺繡針點橢圓繡框內含檢測 (Stitch Point Inside Elliptical Hoop)

## 1. 目標定位
- 目標模組檔: `src/sew_stitch_hoop_ellipse.rs`
- 目標測試檔: `tests/test_sew_stitch_hoop_ellipse.rs`
- 功能簡述: sew-studio 紅筆標記／針點規劃：判定針點（相對繡框中心，0.1mm 單位）是否落在橢圓繡框內縮安全邊距後的範圍內，純整數交叉相乘避免浮點。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: point-in-ellipse test for embroidery hoop with safety margin, 0.1mm units
// Inputs: x_01mm, y_01mm (offset from hoop center), rx_01mm, ry_01mm (semi-axes), margin_01mm
// Outputs: Option<bool> true if inside or on the shrunken ellipse boundary
// Invariants: 0 external dependencies, i128 integer math, no recursion, no static mut

/// @outputs: 3
/// @domain: x_01mm [-10000..10000]
/// @domain: y_01mm [-10000..10000]
/// @domain: rx_01mm [1..10000]
/// @domain: ry_01mm [1..10000]
/// @domain: margin_01mm [0..9999]
pub fn stitch_inside_hoop_ellipse(
    x_01mm: i32,
    y_01mm: i32,
    rx_01mm: i32,
    ry_01mm: i32,
    margin_01mm: i32,
) -> Option<bool>;
```

## 3. 邊界與異常條件 (Domain Guards)
- 任一參數超出 `@domain`，或 `margin_01mm >= rx_01mm`，或 `margin_01mm >= ry_01mm`，第一行守衛回傳 `None`。
- 有效半軸 `a = rx - margin`、`b = ry - margin`；判定式固定（i128）：
  `(x*b)^2 + (y*a)^2 <= (a*b)^2` → `Some(true)`，否則 `Some(false)`。邊界上（含等號）算內含。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 中心點內含；兩軸端點恰在邊界內含、超出 0.1mm 即外。
- 對角邊界鑑別案例：(300,240) 對 a=500,b=300 恰在橢圓上（0.6²+0.8²=1）。
- margin 內縮後原邊界點變外。
- 非法邊界：margin >= 半軸、半軸為 0 回傳 `None`。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：a=500,b=300 時 (300/500)²+(240/300)²=0.36+0.64=1 恰邊界；x=301 時 >1。margin=100 時 a=400，x=400 邊界、x=401 外。

```golden
stitch_inside_hoop_ellipse(0, 0, 500, 300, 0) == Some(true)
stitch_inside_hoop_ellipse(500, 0, 500, 300, 0) == Some(true)
stitch_inside_hoop_ellipse(501, 0, 500, 300, 0) == Some(false)
stitch_inside_hoop_ellipse(-500, 0, 500, 300, 0) == Some(true)
stitch_inside_hoop_ellipse(0, 300, 500, 300, 0) == Some(true)
stitch_inside_hoop_ellipse(0, -301, 500, 300, 0) == Some(false)
stitch_inside_hoop_ellipse(300, 240, 500, 300, 0) == Some(true)
stitch_inside_hoop_ellipse(301, 240, 500, 300, 0) == Some(false)
stitch_inside_hoop_ellipse(400, 0, 500, 300, 100) == Some(true)
stitch_inside_hoop_ellipse(401, 0, 500, 300, 100) == Some(false)
stitch_inside_hoop_ellipse(0, 0, 500, 300, 300).is_none()
stitch_inside_hoop_ellipse(0, 0, 0, 300, 0).is_none()
stitch_inside_hoop_ellipse(10001, 0, 500, 300, 0).is_none()
stitch_inside_hoop_ellipse(0, 0, 500, 300, -1).is_none()
```

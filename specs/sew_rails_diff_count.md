# 模組名稱: 刺繡軌道差異計數 (Rails Diff Count Beyond Tolerance)

## 1. 目標定位
- 目標模組檔: `src/sew_rails_diff_count.rs`
- 目標測試檔: `tests/test_sew_rails_diff_count.rs`
- 功能簡述: sew-studio rails diff：比較兩條等長軌道取樣（0.1mm 單位），計數差異絕對值嚴格大於容差的位置數，純函式無配置。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: count positions where two equal-length rails differ by more than tolerance
// Inputs: a: &[i32], b: &[i32] (0.1mm samples), tol_01mm: i32
// Outputs: Option<usize> count of positions with |a[i]-b[i]| > tol
// Invariants: 0 external dependencies, bounded loop, no recursion, no static mut

/// @outputs: 2
/// @domain: a.len() == b.len(), a.len() <= 100000
/// @domain: tol_01mm [0..10000]
pub fn rails_diff_count(a: &[i32], b: &[i32], tol_01mm: i32) -> Option<usize>;
```

## 3. 邊界與異常條件 (Domain Guards)
- `a.len() != b.len()`、`a.len() > 100000`、或 `tol_01mm` 超出 `[0..10000]`，第一行守衛回傳 `None`。
- 差異以 i64 計算防 i32 溢位；判定固定為嚴格大於：`|a[i] - b[i]| > tol` 才計數，恰等於容差不計。
- 空切片（等長 0）回傳 `Some(0)`。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 恰等於容差不計、容差多 0.1mm 計數的鑑別案例。
- 負差異取絕對值；空切片；長度不匹配與容差非法回傳 `None`。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：a=[0,10,20,-5], b=[0,15,26,-5], tol=5：差異 0,5,6,0 → 僅 6>5，計 1；tol=4 → 5,6 計 2；tol=6 → 計 0。

```golden
rails_diff_count(&[0, 10, 20, -5], &[0, 15, 26, -5], 5) == Some(1)
rails_diff_count(&[0, 10, 20, -5], &[0, 15, 26, -5], 4) == Some(2)
rails_diff_count(&[0, 10, 20, -5], &[0, 15, 26, -5], 6) == Some(0)
rails_diff_count(&[100, -100], &[90, -90], 10) == Some(0)
rails_diff_count(&[100, -100], &[89, -90], 10) == Some(1)
rails_diff_count(&[], &[], 0) == Some(0)
rails_diff_count(&[1, 2], &[1], 0).is_none()
rails_diff_count(&[1], &[1], -1).is_none()
rails_diff_count(&[1], &[1], 10001).is_none()
```

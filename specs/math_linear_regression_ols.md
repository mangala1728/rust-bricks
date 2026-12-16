# 模組名稱: 普通最小平方法 OLS 一維線性回歸與 R2 計算器 (Ordinary Least Squares 1D Linear Regression & R-squared)

## 1. 目標定位
- 目標模組檔: `src/math_linear_regression_ols.rs`
- 目標測試檔: `tests/test_math_linear_regression_ols.rs`
- 功能簡述: 統計迴歸分析與趨勢估算之普通最小平方法 (OLS) 純函式。輸入成對數據點 $(x_i, y_i)$，無配置計算最佳擬合斜率 $m$、截距 $b$ 與判定係數 $R^2$。
- 修訂紀錄（2026-12-14 巡邏）：舊版 golden 只有完美直線與退化案例，反退化突變閘門三輪皆攔截（突變存活，issue #15）。本版補不完美擬合、負斜率、常數 y、大偏移 x 的手算黃金向量，使斜率／截距／R2 公式突變可被殺死；介面與公式不變。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: Ordinary Least Squares (OLS) 1D linear regression with slope, intercept, and R-squared
// Inputs: x: &[f64], y: &[f64]
// Outputs: Option<(f64, f64, f64)> (slope, intercept, r_squared)
// Invariants: 0 external dependencies, line 1 domain guard, functions <= 60 lines

/// @outputs: 3
/// @domain: x.len() >= 2, x.len() == y.len(), x and y finite, variance of x > 0
pub fn math_linear_regression_ols(
    x: &[f64],
    y: &[f64],
) -> Option<(f64, f64, f64)>;
```

## 3. 邊界與異常條件 (Domain Guards)
- 若 `x.len() < 2 || x.len() != y.len()`，立即回傳 `None`。
- 檢查所有數據皆為有限數值，若含 `NaN` 或 `Infinite` 立即回傳 `None`。
- 計算平均值：
  - `let n = x.len() as f64;`
  - `let mean_x = sum(x) / n; let mean_y = sum(y) / n;`
  - 累加變異量：
    - `ss_xx = sum((x_i - mean_x)^2)`
    - `ss_yy = sum((y_i - mean_y)^2)`
    - `ss_xy = sum((x_i - mean_x) * (y_i - mean_y))`
- 若 `ss_xx <= 1e-14` (所有 $x$ 座標重疊退化)，立即回傳 `None`。
- 計算：
  - 斜率：`slope = ss_xy / ss_xx`
  - 截距：`intercept = mean_y - slope * mean_x`
  - 判定係數：若 `ss_yy <= 1e-14` 則 `r2 = 1.0`，否則 `r2 = (ss_xy * ss_xy) / (ss_xx * ss_yy)`。
- 回傳 `Some((slope, intercept, r2))`。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求
- 精確直線 $y = 2x + 1$：`x = [1,2,3,4], y = [3,5,7,9]` → slope 2、intercept 1、r2 1。
- 不完美擬合（手算）：`x = [0,1,2,3], y = [1,2,2,3]`，mean_x=1.5、mean_y=2、ss_xx=5、ss_xy=3、ss_yy=2 → slope 0.6、intercept 1.1、r2 0.9。
- 負斜率（手算）：`x = [0,1,2,3], y = [3,2,2,1]` → slope -0.6、intercept 2.9、r2 0.9。
- 常數 y：`x = [0,1,2], y = [5,5,5]` → slope 0、intercept 5、r2 1（ss_yy 退化分支）。
- 大偏移 x：`x = [1000,1001,1002], y = [0,1,2]` → slope 1、intercept -1000、r2 1。
- 長度不匹配、x 退化為常數、含 NaN/Infinite 時回傳 `None`。

```golden
let x = [1.0, 2.0, 3.0, 4.0];
let y = [3.0, 5.0, 7.0, 9.0];
let (m, b, r2) = math_linear_regression_ols(&x, &y).unwrap();
(m - 2.0).abs() < 1e-12
(b - 1.0).abs() < 1e-12
(r2 - 1.0).abs() < 1e-12
let (m2, b2, r22) = math_linear_regression_ols(&[0.0, 1.0, 2.0, 3.0], &[1.0, 2.0, 2.0, 3.0]).unwrap();
(m2 - 0.6).abs() < 1e-12
(b2 - 1.1).abs() < 1e-12
(r22 - 0.9).abs() < 1e-12
let (m3, b3, r23) = math_linear_regression_ols(&[0.0, 1.0, 2.0, 3.0], &[3.0, 2.0, 2.0, 1.0]).unwrap();
(m3 + 0.6).abs() < 1e-12
(b3 - 2.9).abs() < 1e-12
(r23 - 0.9).abs() < 1e-12
let (m4, b4, r24) = math_linear_regression_ols(&[0.0, 1.0, 2.0], &[5.0, 5.0, 5.0]).unwrap();
m4.abs() < 1e-12
(b4 - 5.0).abs() < 1e-12
(r24 - 1.0).abs() < 1e-12
let (m5, b5, r25) = math_linear_regression_ols(&[1000.0, 1001.0, 1002.0], &[0.0, 1.0, 2.0]).unwrap();
(m5 - 1.0).abs() < 1e-9
(b5 + 1000.0).abs() < 1e-9
(r25 - 1.0).abs() < 1e-12
math_linear_regression_ols(&[1.0, 1.0], &[2.0, 3.0]).is_none()
math_linear_regression_ols(&[1.0], &[2.0]).is_none()
math_linear_regression_ols(&x, &[1.0, 2.0]).is_none()
math_linear_regression_ols(&[0.0, f64::NAN], &[1.0, 2.0]).is_none()
math_linear_regression_ols(&[0.0, 1.0], &[1.0, f64::INFINITY]).is_none()
math_linear_regression_ols(&[], &[]).is_none()
```

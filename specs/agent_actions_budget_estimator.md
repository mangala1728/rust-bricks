# 模組名稱: GitHub Actions 免費額度用量分級 (Actions Budget Verdict)

## 1. 目標定位
- 目標模組檔: `src/agent_actions_budget_estimator.rs`
- 目標測試檔: `tests/test_agent_actions_budget_estimator.rs`
- 功能簡述: 巡邏估算 Actions 用量（已用 + 本期預估追加）占免費額度的比例並分級，純整數運算。背景：rust-bricks 農夫每 3 小時跑一次，曾爆額度波及其他 repo；>80% 必須警告降速。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: classify projected GitHub Actions usage against free quota
// Inputs: used_minutes, quota_minutes, projected_extra_minutes (all u32 minutes)
// Outputs: Option<u8> verdict (0=ok, 1=watch, 2=warn-slow-down, 3=exhausted)
// Invariants: 0 external dependencies, integer math only, no recursion, no static mut

/// @outputs: 5
/// @domain: used_minutes [0..100000]
/// @domain: quota_minutes [1..100000]
/// @domain: projected_extra_minutes [0..100000]
pub fn actions_budget_verdict(
    used_minutes: u32,
    quota_minutes: u32,
    projected_extra_minutes: u32,
) -> Option<u8>;
```

## 3. 邊界與異常條件 (Domain Guards)
- 任一參數超出 `@domain`（含 `quota_minutes == 0`）第一行守衛回傳 `None`。
- 總量 `total = used_minutes + projected_extra_minutes`（u64 運算防溢位）。
- 分級以總量占額度比例判定，邊界歸屬固定如下（不可改）：
  - `total * 100 < quota_minutes * 50`（<50%）→ `Some(0)`
  - `50% <= 比例 <= 80%`（即 `total * 100 <= quota_minutes * 80`）→ `Some(1)`
  - `80% < 比例 < 100%` → `Some(2)`（警告：建議農夫降速）
  - `比例 >= 100%`（`total >= quota_minutes`）→ `Some(3)`
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`，禁用未附 `// @safety-proof:` 的 `unwrap/expect/panic!`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 額度 2000 分鐘（免費層）下逐一驗證 50%、80%、100% 三個邊界的兩側（999/1000、1600/1601、1999/2000）。
- 預估追加量必須計入：已用低但加追加後跨級的案例。
- 非法邊界：`quota_minutes = 0`、任一參數 >100000 回傳 `None`。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：2000 的 50%=1000、80%=1600、100%=2000，邊界歸屬依第 3 節。

```golden
// <50% ok；恰 50% 進入 watch
actions_budget_verdict(0, 2000, 0) == Some(0)
actions_budget_verdict(999, 2000, 0) == Some(0)
actions_budget_verdict(1000, 2000, 0) == Some(1)
// 恰 80% 仍 watch；80% 多 1 分鐘即 warn
actions_budget_verdict(1600, 2000, 0) == Some(1)
actions_budget_verdict(1601, 2000, 0) == Some(2)
// 100% 前一分鐘 warn；恰 100% exhausted
actions_budget_verdict(1999, 2000, 0) == Some(2)
actions_budget_verdict(2000, 2000, 0) == Some(3)
actions_budget_verdict(2500, 2000, 0) == Some(3)
// 預估追加量計入：已用 1500 + 追加 101 = 1601 > 80%
actions_budget_verdict(1500, 2000, 101) == Some(2)
actions_budget_verdict(1500, 2000, 100) == Some(1)
// 非 2000 額度：3000 的 80% = 2400
actions_budget_verdict(2400, 3000, 0) == Some(1)
actions_budget_verdict(2401, 3000, 0) == Some(2)
// 非法邊界一律拒絕
actions_budget_verdict(0, 0, 0).is_none()
actions_budget_verdict(100001, 2000, 0).is_none()
actions_budget_verdict(0, 100001, 0).is_none()
actions_budget_verdict(0, 2000, 100001).is_none()
```

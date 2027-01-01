# 模組名稱: 農夫壓力連敗分級 (Farmer Pressure Streak Classifier)

## 1. 目標定位
- 目標模組檔: `src/agent_pressure_streak.rs`
- 目標測試檔: `tests/test_agent_pressure_streak.rs`
- 功能簡述: 雲端農夫壓力紅燈的純整數分級：連續失敗輪數 streak 對凍結門檻 limit 分三級——0=正常、1=警告（距凍結 ≤2 輪）、2=凍結（streak ≥ limit）。背景：2026-12-15/18 兩度連敗 5 輪觸發凍結（issue #16/#18），分級判定需可窮舉、邊界兩側可測。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: classify consecutive-failure streak against freeze limit
// Inputs: streak: u32, limit: u32
// Outputs: Option<u32> 0=ok, 1=warn (within 2 of limit), 2=frozen
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 3
/// @domain: streak [0..1000000]
/// @domain: limit [1..1000000]
pub fn pressure_streak_level(streak: u32, limit: u32) -> Option<u32>;
```

## 3. 邊界與異常條件 (Domain Guards)
- `limit == 0` 或任一參數 >1000000，第一行守衛回傳 `None`。
- `streak >= limit` 回傳 `Some(2)`（恰等於門檻即凍結，鑑別 > 與 >=）。
- `streak + 2 >= limit`（且未凍結）回傳 `Some(1)`；否則 `Some(0)`。注意 streak 接近 u32 上限時先守衛 domain 再加法，禁止溢位。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 門檻 5（現行農夫設定）邊界兩側：streak 2=正常、3=警告、4=警告、5=凍結、6=凍結。
- 小門檻：limit=1 時 streak 0=警告（距凍結 1 輪）、streak 1=凍結；limit=2 時 streak 0=警告。
- 非法邊界：limit=0、任一參數 1000001 回傳 `None`；上限整數點 streak=limit=1000000 凍結。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：limit=5，警告區為 streak ∈ {3,4}（streak+2>=5 且 streak<5）；streak=2 時 2+2=4<5 正常。limit=3、streak=0 時 0+2=2<3，正常 Some(0)（2026-12-28 巡邏修正：原稿誤寫 Some(1)，農夫三輪皆算對、規格錯，見 issue #19）。

```golden
pressure_streak_level(0, 5) == Some(0)
pressure_streak_level(2, 5) == Some(0)
pressure_streak_level(3, 5) == Some(1)
pressure_streak_level(4, 5) == Some(1)
pressure_streak_level(5, 5) == Some(2)
pressure_streak_level(6, 5) == Some(2)
pressure_streak_level(0, 1) == Some(1)
pressure_streak_level(1, 1) == Some(2)
pressure_streak_level(0, 2) == Some(1)
pressure_streak_level(0, 3) == Some(0)
pressure_streak_level(0, 4) == Some(0)
pressure_streak_level(1000000, 1000000) == Some(2)
pressure_streak_level(0, 0).is_none()
pressure_streak_level(5, 0).is_none()
pressure_streak_level(1000001, 5).is_none()
pressure_streak_level(0, 1000001).is_none()
```

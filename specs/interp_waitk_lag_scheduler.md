# 模組名稱: 即時口譯 Wait-k 緩衝延遲與斷句排程器 (interp_waitk_lag_scheduler)

## 1. 目標定位
- 目標模組檔: `src/interp_waitk_lag_scheduler.rs`
- 目標測試檔: `tests/test_interp_waitk_lag_scheduler.rs`
- 對應專案: `mangala1728/ai-interpreter`（AI 即時口譯與串流斷句排程）
- 功能簡述: 針對即時語音辨識（ASR）串流緩衝狀態，依經典同聲傳譯 **Wait-k** 與 **Ear-Voice Span (EVS)** 上限控制理論，以純整數毫秒判定當前應採取「繼續等待 (`0 = HOLD`)」、「依句讀/語氣自然吐出 (`1 = FLUSH_CLAUSE`)」、或「超過最大延遲強制吐出 (`2 = FORCE_FLUSH`)」，並回傳當前 EVS 延遲毫秒數。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- 具名函式簽章：
  ```rust
  /// @outputs: 4
  /// @domain: buffered_tokens [0..500]
  /// @domain: wait_k [1..50]
  /// @domain: oldest_token_ms [0..86400000]
  /// @domain: now_ms [0..86400000]
  /// @domain: max_lag_ms [200..30000]
  /// @domain: has_clause_punct [0..1]
  pub fn interp_schedule_action(
      buffered_tokens: u16,
      wait_k: u16,
      oldest_token_ms: u32,
      now_ms: u32,
      max_lag_ms: u32,
      has_clause_punct: u8,
  ) -> Option<(u8, u32)>;
  ```
  - 回傳值 `Some((action_code, evs_lag_ms))`：
    - `evs_lag_ms = now_ms - oldest_token_ms`（當 `buffered_tokens == 0` 時固定為 `0`）。
    - **逾時優先級守則（鐵律 11）**：
      1. 若 `buffered_tokens == 0`，直接回傳 `Some((0, 0))`（無內容可吐，HOLD）。
      2. 若 `evs_lag_ms >= max_lag_ms`，無論詞數是否達 `wait_k`，優先回傳 `Some((2, evs_lag_ms))`（FORCE_FLUSH）。
      3. 若 `has_clause_punct == 1`（偵測到自然句讀）或 `buffered_tokens >= wait_k`，回傳 `Some((1, evs_lag_ms))`（FLUSH_CLAUSE）。
      4. 其餘回傳 `Some((0, evs_lag_ms))`（HOLD）。

## 3. 邊界與異常條件 (Domain Guards)
- 函式第一行守衛：
  - `if buffered_tokens > 500 || wait_k < 1 || wait_k > 50 || oldest_token_ms > 86_400_000 || now_ms > 86_400_000 || max_lag_ms < 200 || max_lag_ms > 30_000 || has_clause_punct > 1 { return None; }`
- 若 `buffered_tokens > 0 && now_ms < oldest_token_ms`（時間倒流），必須回傳 `None`。
- 單一函式長度嚴格 $\le 60$ 行，控制流巢狀深度 $\le 2$，禁止遞迴與 `static mut`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// 空緩衝區恆等：HOLD (0), lag = 0
interp_schedule_action(0, 5, 1000, 1500, 3000, 0) == Some((0, 0))
// 未達 wait_k 且無句讀且未超時：3 < 5, lag = 800 < 3000 -> HOLD (0, 800)
interp_schedule_action(3, 5, 1000, 1800, 3000, 0) == Some((0, 800))
// 逾時優先級高於一切：即使只有 2 詞且有句讀，lag = 3000 >= max_lag 3000 -> FORCE_FLUSH (2, 3000)
interp_schedule_action(2, 5, 1000, 4000, 3000, 1) == Some((2, 3000))
// 未超時但遇到自然句讀：2 < 5, punct=1, lag=1200 -> FLUSH_CLAUSE (1, 1200)
interp_schedule_action(2, 5, 1000, 2200, 3000, 1) == Some((1, 1200))
// 未超時且詞數達到 wait_k：5 >= 5, punct=0, lag=1500 -> FLUSH_CLAUSE (1, 1500)
interp_schedule_action(5, 5, 1000, 2500, 3000, 0) == Some((1, 1500))
// 貼邊上下界測試：wait_k=1, max_lag_ms=200 與 buffered_tokens=500, wait_k=50, max_lag_ms=30000
interp_schedule_action(1, 1, 1000, 1100, 200, 0) == Some((1, 100))
interp_schedule_action(500, 50, 0, 29_999, 30_000, 0) == Some((1, 29_999))
// 非法邊界拒絕：時間倒流、wait_k=0、max_lag 超界、punct=2
interp_schedule_action(2, 5, 2000, 1500, 3000, 0).is_none()
interp_schedule_action(2, 0, 1000, 1500, 3000, 0).is_none()
interp_schedule_action(2, 5, 1000, 1500, 199, 0).is_none()
interp_schedule_action(2, 5, 1000, 1500, 3000, 2).is_none()
```

# 模組名稱: 突變殺傷率基點計算 (Mutant Kill Rate in Basis Points)

## 1. 目標定位
- 目標模組檔: `src/gate_mutant_kill_bp.rs`
- 目標測試檔: `tests/test_gate_mutant_kill_bp.rs`
- 功能簡述: 反退化突變閘門的殺傷率純整數計算：killed/total 換算基點（bp，10000 = 100%），無條件捨去。背景：2026-12-13 農夫因突變存活卡關（issue #15），殺傷率需可窮舉判定。
- 修訂紀錄（2026-12-21 巡邏）: 本版規格 2026-12-16/17 三輪 attempt 皆死於突變存活（issue #17）。修訂補上鑑別向量：捨去至 0（1/1000000）、上限整數點（1000000/1000000）、七分之幾的非整除捨去、killed>total 在上限附近（1000000/999999）。測試必須逐條精確斷言下方每一條 golden（禁止弱斷言、禁止只斷言範圍），使邊界突變（> 改 >=、捨去改進位、守衛上限偏移）必被殺死。

## 2. 09 合約介面定義
```rust
// ## Map
// Role: mutant kill rate in basis points, floor division, integer only
// Inputs: killed: u32, total: u32
// Outputs: Option<u32> basis points in [0..10000]
// Invariants: 0 external dependencies, no floats, no recursion, no static mut

/// @outputs: 2
/// @domain: killed [0..1000000]
/// @domain: total [1..1000000]
pub fn mutant_kill_bp(killed: u32, total: u32) -> Option<u32>;
```

## 3. 邊界與異常條件 (Domain Guards)
- `total == 0`、`killed > total`、或任一參數 >1000000，第一行守衛回傳 `None`。
- 公式固定：`(killed as u64 * 10000 / total as u64) as u32`（整數除法無條件捨去，不四捨五入）。
- 單一函式 ≤60 行，巢狀深度 ≤2，禁止遞迴與 `static mut`。

## 4. 確定性黃金值測試要求 (Golden Value Tests)
- 全殺=10000、全存活=0、上限整數點 1000000/1000000=10000。
- 捨去而非四捨五入的鑑別案例：1/3、2/3、1/6、1/7、3/7、6/7。
- 捨去至 0 的鑑別案例：1/1000000=0（進位或四捨五入實作會給 1 或更多，必須被此向量殺死）。
- 非法邊界：total=0、killed>total（含上限附近 1000000/999999）、任一參數 1000001 回傳 `None`。

## 5. 機器可驗證的黃金向量（```golden 區塊）
預期值手算：1/3=3333.33…→3333；2/3=6666.66…→6666（捨去）；1/6=1666.66…→1666；1/7=1428.57…→1428；3/7=4285.71…→4285；6/7=8571.42…→8571；79/80=9875 整除；1/1000000=0.01→0；9999/10000=9999 整除。

```golden
mutant_kill_bp(0, 10) == Some(0)
mutant_kill_bp(10, 10) == Some(10000)
mutant_kill_bp(1, 3) == Some(3333)
mutant_kill_bp(2, 3) == Some(6666)
mutant_kill_bp(1, 6) == Some(1666)
mutant_kill_bp(1, 7) == Some(1428)
mutant_kill_bp(3, 7) == Some(4285)
mutant_kill_bp(6, 7) == Some(8571)
mutant_kill_bp(79, 80) == Some(9875)
mutant_kill_bp(1, 2) == Some(5000)
mutant_kill_bp(999999, 1000000) == Some(9999)
mutant_kill_bp(1, 1000000) == Some(0)
mutant_kill_bp(9999, 10000) == Some(9999)
mutant_kill_bp(1000000, 1000000) == Some(10000)
mutant_kill_bp(0, 0).is_none()
mutant_kill_bp(5, 0).is_none()
mutant_kill_bp(11, 10).is_none()
mutant_kill_bp(1000000, 999999).is_none()
mutant_kill_bp(1000001, 1000001).is_none()
mutant_kill_bp(0, 1000001).is_none()
```

# 模組名稱: 梵語 IAST 音節計數與經典頌詩格律分類器 (sanskrit_chandas_meter)

## 1. 目標定位
- 目標模組檔: `src/sanskrit_chandas_meter.rs`
- 目標測試檔: `tests/test_sanskrit_chandas_meter.rs`
- 對應專案: `mangala1728/Sanskrit-Classic-Translation`（古梵語經典翻譯漏音節／漏頌機械門禁）
- 功能簡述: 依據古典梵語格律學（Pingala《Chandas-śāstra》），計算 IAST 羅馬轉寫梵語詩句（單一 Pāda 四分之一頌）中的音節總數（Akṣara / 母音核數），並依標準音節數分類為常見吠陀與史詩格律（`1 = Gayatri (6)`、`2 = Anushtubh / Shloka (8)`、`3 = Trishtubh (11)`、`4 = Jagati (12)`、`0 = Other`）。

## 2. 09 合約介面定義
- 檔案開頭必備 `//! ## Map`（含 Role, Inputs, Outputs, Invariants）。
- IAST 母音核規則（雙母音 `ai` / `au` 須視為單一長母音核，不分拆為 2 個音節；不區分大小寫）：
  - 雙字母母音核：`ai`、`au`（優先匹配，計為 1 個音節並跳過 2 個字元）。
  - 單字母母音核：`a`, `ā`, `i`, `ī`, `u`, `ū`, `ṛ`, `ṝ`, `ḷ`, `ḹ`, `e`, `o`（各計為 1 個音節）。
  - 其餘輔音、空白、連字號、標點皆不計為音節核。
- 具名函式簽章：
  ```rust
  /// @outputs: 2
  /// @domain: max_len [1..4096]
  pub fn sanskrit_count_syllables(iast_pada: &str, max_len: usize) -> Option<u16>;

  /// @outputs: 5
  /// @domain: syllable_count [1..64]
  pub fn sanskrit_classify_pada_meter(syllable_count: u16) -> Option<u8>;
  ```

## 3. 邊界與異常條件 (Domain Guards)
- `sanskrit_count_syllables`:
  - 第一行守衛：`if max_len < 1 || max_len > 4096 || iast_pada.is_empty() || iast_pada.len() > max_len { return None; }`
- `sanskrit_classify_pada_meter`:
  - 第一行守衛：`if syllable_count < 1 || syllable_count > 64 { return None; }`
  - 對應：`6 => Some(1)` (Gāyatrī pāda), `8 => Some(2)` (Anuṣṭubh / Śloka pāda), `11 => Some(3)` (Triṣṭubh pāda), `12 => Some(4)` (Jagatī pāda), 其餘 `=> Some(0)`。
- 單一函式長度嚴格 $\le 60$ 行，控制流巢狀深度 $\le 2$，禁止遞迴與 `static mut`。

## 4. 機器可驗證的黃金向量 (```golden)

```golden
// 《薄伽梵歌》1.1 第一個 Pāda: "dharma-kṣetre kuru-kṣetre" -> a, e, e, u, u, e, e = 7? 注意 dhar-ma-kṣe-tre ku-ru-kṣe-tre = 8 音節 (a, a, e, e, u, u, e, e)
sanskrit_count_syllables("dharma-kṣetre kuru-kṣetre", 256) == Some(8)
// 雙母音 ai / au 必須算 1 個音節："gaurāṅga" -> au, ā, a = 3 音節；"caitanya" -> ai, a, a = 3 音節
sanskrit_count_syllables("gaurāṅga", 256) == Some(3)
sanskrit_count_syllables("caitanya", 256) == Some(3)
// 含母音 ṛ："kṛṣṇa" -> ṛ, a = 2 音節；大寫混合 "OM NAMO" -> o, a, o = 3 音節
sanskrit_count_syllables("kṛṣṇa", 256) == Some(2)
sanskrit_count_syllables("OM NAMO", 256) == Some(3)
// 格律分類：6=Gayatri(1), 8=Anushtubh(2), 11=Trishtubh(3), 12=Jagati(4), 14=Other(0)
sanskrit_classify_pada_meter(6) == Some(1)
sanskrit_classify_pada_meter(8) == Some(2)
sanskrit_classify_pada_meter(11) == Some(3)
sanskrit_classify_pada_meter(12) == Some(4)
sanskrit_classify_pada_meter(14) == Some(0)
// 貼邊上下界測試：max_len=1, 4096；syllable_count=1, 64
sanskrit_count_syllables("a", 1) == Some(1)
sanskrit_count_syllables("a", 4096) == Some(1)
sanskrit_classify_pada_meter(1) == Some(0)
sanskrit_classify_pada_meter(64) == Some(0)
// 非法邊界拒絕
sanskrit_count_syllables("", 256).is_none()
sanskrit_count_syllables("kṛṣṇa", 0).is_none()
sanskrit_count_syllables("kṛṣṇa", 4097).is_none()
sanskrit_classify_pada_meter(0).is_none()
sanskrit_classify_pada_meter(65).is_none()
```

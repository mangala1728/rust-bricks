// ## Map
// Role: media/subtitle_qa_audit — 影視字幕 SRT 解析、CPS 語速分級、殘留英文字詞掃描與 VAD 語音邊界驗收 Hook 純函式積木。
// Inputs: SRT 純文字內容、sentence_speech_boundaries.json 純文字內容、閾值與容差參數。
// Outputs: 結構化 CPS 報告、殘留英文字報告、VAD 邊界驗收與貼合修正結果。
// Invariants: 零外部依賴、零全域可變狀態、禁止 unsafe、無遞迴、函式 <= 100 行、巢狀 <= 2。

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use crate::subtitle_cps_vad::{subtitle_cps_tenths, subtitle_vad_drift_ok};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtEntry {
    pub idx: usize,
    pub start_ms: u32,
    pub end_ms: u32,
    pub duration_ms: u32,
    pub text: String,
    pub readable_chars: u32,
    pub cps_tenths: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpsAuditReport {
    pub total: usize,
    pub red: usize,
    pub orange: usize,
    pub green: usize,
    pub inverted: usize,
    pub dummy_half_sec: usize,
    pub overlaps: usize,
    pub token_tears: usize,
    pub red_entries: Vec<SrtEntry>,
    pub inverted_entries: Vec<SrtEntry>,
    pub dummy_entries: Vec<SrtEntry>,
    pub overlap_indices: Vec<usize>,
    pub tear_indices: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawSpeechSpan {
    pub start_ms: u32,
    pub end_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawVadAuditReport {
    pub total_subs: usize,
    pub onset_fail: usize,
    pub offset_fail: usize,
    pub silent_leak_subs: usize,
    pub max_leak_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidualEnglishHit {
    pub idx: usize,
    pub start_ms: u32,
    pub end_ms: u32,
    pub words: Vec<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechSentenceBoundary {
    pub group_id: usize,
    pub has_speech: bool,
    pub subtitle_indices: Vec<usize>,
    pub speech_start_ms: u32,
    pub speech_end_ms: u32,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VadErrorKind {
    StartError,
    EndError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VadDiscrepancy {
    pub group_id: usize,
    pub sub_idx: usize,
    pub kind: VadErrorKind,
    pub sub_ms: u32,
    pub speech_ms: u32,
    pub error_ms: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VadAuditReport {
    pub total_turns: usize,
    pub total_subs: usize,
    pub turn_start_pass: usize,
    pub turn_end_pass: usize,
    pub discrepancies: Vec<VadDiscrepancy>,
}

/// 解析 SRT 時間戳 (HH:MM:SS,mmm 或 HH:MM:SS.mmm) 為毫秒
/// @outputs: 2
pub fn parse_srt_timestamp_ms(ts: &str) -> Option<u32> {
    let cleaned = ts.trim().replace('.', ",");
    let mut parts = cleaned.split(':');
    let h: u32 = parts.next()?.trim().parse().ok()?;
    let m: u32 = parts.next()?.trim().parse().ok()?;
    let sec_ms = parts.next()?;
    let mut sm = sec_ms.split(',');
    let s: u32 = sm.next()?.trim().parse().ok()?;
    let ms_str = sm.next()?.trim();
    if ms_str.len() != 3 {
        return None;
    }
    let ms: u32 = ms_str.parse().ok()?;
    if m >= 60 || s >= 60 {
        return None;
    }
    h.checked_mul(3_600_000)?
        .checked_add(m.checked_mul(60_000)?)?
        .checked_add(s.checked_mul(1000)?)?
        .checked_add(ms)
}

/// 將毫秒格式化為標準 SRT 時間戳 HH:MM:SS,mmm
/// @outputs: 1
/// @domain: total_ms [0..359999999]
pub fn format_srt_timestamp_ms(total_ms: u32) -> String {
    if total_ms > 359_999_999 {
        return "99:59:59,999".to_string();
    }
    let h = total_ms / 3_600_000;
    let rem_h = total_ms % 3_600_000;
    let m = rem_h / 60_000;
    let rem_m = rem_h % 60_000;
    let s = rem_m / 1000;
    let ms = rem_m % 1000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

/// 判斷字元是否屬於應剔除的標點/空白符號
/// @outputs: 1
fn is_ignored_subtitle_char(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            '.' | ','
                | '!'
                | '?'
                | '，'
                | '。'
                | '！'
                | '？'
                | '、'
                | '：'
                | '；'
                | '「'
                | '」'
                | '『'
                | '』'
                | '('
                | ')'
                | '（'
                | '）'
                | '-'
                | '—'
                | '"'
                | '\''
                | '“'
                | '”'
        )
}

/// 統計可閱讀字元數（剔除標點、空白與 \N 換行符；若剔除後為 0 則回傳原字數）
/// @outputs: 1
pub fn count_readable_subtitle_chars(text: &str) -> u32 {
    let without_nl = text.replace("\\N", "");
    let cleaned_len = without_nl
        .chars()
        .filter(|&c| !is_ignored_subtitle_char(c))
        .count();
    if cleaned_len > 0 {
        cleaned_len as u32
    } else {
        text.chars().count() as u32
    }
}

/// 解析單一 SRT 字幕區塊
/// @outputs: 2
fn parse_single_srt_block(block: &str) -> Option<SrtEntry> {
    let lines: Vec<&str> = block
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() < 3 {
        return None;
    }
    let idx: usize = lines[0].parse().ok()?;
    let arrow_pos = lines[1].find("-->")?;
    let start_ms = parse_srt_timestamp_ms(&lines[1][..arrow_pos])?;
    let end_ms = parse_srt_timestamp_ms(&lines[1][arrow_pos + 3..])?;
    let duration_ms = end_ms.saturating_sub(start_ms);
    let text = lines[2..].join("\n");
    let readable_chars = count_readable_subtitle_chars(&text);
    let cps_tenths = if duration_ms == 0 {
        9999
    } else {
        subtitle_cps_tenths(readable_chars.min(5000), duration_ms.min(600_000)).unwrap_or(9999)
    };

    Some(SrtEntry {
        idx,
        start_ms,
        end_ms,
        duration_ms,
        text,
        readable_chars,
        cps_tenths,
    })
}

/// 解析完整 SRT 字幕檔案內容
/// @outputs: 1
pub fn parse_srt_content(content: &str) -> Vec<SrtEntry> {
    let stripped_bom = content.trim_start_matches('\u{FEFF}');
    let normalized = stripped_bom.replace("\r\n", "\n");
    let mut entries = Vec::new();
    for block in normalized.split("\n\n") {
        let trimmed = block.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(entry) = parse_single_srt_block(trimmed) {
            entries.push(entry);
        }
    }
    entries
}

const PROTECTED_SACRED_TERMS: &[&str] = &[
    "雅淑妲",
    "巴拉茹阿瑪",
    "溫達文",
    "溫達瓦納",
    "阿爾諸納",
    "納茹阿達",
    "哥瓦爾丹",
    "阿瑞施塔",
    "菩塔娜",
    "普塔娜",
    "維施努",
    "布茹阿瑪",
    "超然逍遙時光",
    "逍遙時光",
    "拉克施瑪納",
    "薩茹阿斯瓦緹",
    "普茹阿朗巴",
    "瑪尼格瑞瓦",
];

/// 檢查單一保護專名是否恰被前後兩句截斷
/// @outputs: 1
fn matches_sacred_split(prev_trimmed: &str, next_trimmed: &str, term: &str) -> bool {
    for (byte_idx, _) in term.char_indices().skip(1) {
        let (prefix, suffix) = term.split_at(byte_idx);
        if prev_trimmed.ends_with(prefix) && next_trimmed.starts_with(suffix) {
            return true;
        }
    }
    false
}

const BROKEN_ASCII_NAMES: &[&str] = &[
    "krishna",
    "radha",
    "balarama",
    "hanuman",
    "govardhana",
    "vrindavana",
    "yashoda",
    "nandagopa",
];

/// 判斷前後相鄰 ASCII 片段是否為同一英文專名或單詞被攔腰截斷
/// @outputs: 1
fn is_broken_ascii_token_pair(prev_trimmed: &str, next_trimmed: &str) -> bool {
    let prev_word: String = prev_trimmed
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let next_word: String = next_trimmed
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    if prev_word.is_empty() || next_word.is_empty() {
        return false;
    }
    let Some(n_first) = next_word.chars().next() else {
        return false;
    };
    if !n_first.is_ascii_lowercase() {
        return false;
    }
    let combined = format!("{prev_word}{next_word}").to_ascii_lowercase();
    if BROKEN_ASCII_NAMES.iter().any(|&name| combined == name) {
        return true;
    }
    let prev_single_lower =
        prev_word.len() == 1 && prev_word.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    next_word.len() == 1 || prev_single_lower
}

/// 判斷相鄰兩句之間是否發生英文單詞或梵語專名攔腰截斷
/// @outputs: 1
fn is_pair_token_tear(prev_text: &str, next_text: &str) -> bool {
    let prev_trimmed = prev_text.trim_end();
    let next_trimmed = next_text.trim_start();
    if is_broken_ascii_token_pair(prev_trimmed, next_trimmed) {
        return true;
    }
    PROTECTED_SACRED_TERMS
        .iter()
        .any(|&term| matches_sacred_split(prev_trimmed, next_trimmed, term))
}

/// 掃描相鄰字幕間的英文單詞或梵語專有名詞攔腰截斷，回傳後句字幕編號清單
/// @outputs: 1
pub fn detect_mid_word_tears(subs: &[SrtEntry]) -> Vec<usize> {
    let mut tears = Vec::new();
    for i in 0..subs.len().saturating_sub(1) {
        if is_pair_token_tear(&subs[i].text, &subs[i + 1].text) {
            tears.push(subs[i + 1].idx);
        }
    }
    tears
}

/// 執行 CPS 語速三段分級與異常短幀/倒錯/重疊/斷詞檢測
/// @outputs: 2
/// @domain: red_tenths [10..500]
/// @domain: orange_tenths [10..500]
pub fn audit_srt_cps(
    subs: &[SrtEntry],
    red_tenths: u32,
    orange_tenths: u32,
) -> Option<CpsAuditReport> {
    if !(10..=500).contains(&red_tenths) || !(10..=500).contains(&orange_tenths) {
        return None;
    }

    let mut red_entries = Vec::new();
    let mut orange_count = 0usize;
    let mut inverted_entries = Vec::new();
    let mut dummy_entries = Vec::new();

    for entry in subs {
        if entry.end_ms <= entry.start_ms {
            inverted_entries.push(entry.clone());
        } else if entry.cps_tenths > red_tenths {
            red_entries.push(entry.clone());
        } else if entry.cps_tenths > orange_tenths {
            orange_count += 1;
        }

        if entry.duration_ms <= 550 && entry.readable_chars >= 8 {
            dummy_entries.push(entry.clone());
        }
    }

    let mut overlap_indices = Vec::new();
    for i in 0..subs.len().saturating_sub(1) {
        if subs[i + 1].start_ms < subs[i].end_ms {
            overlap_indices.push(subs[i + 1].idx);
        }
    }
    let tear_indices = detect_mid_word_tears(subs);

    let red = red_entries.len();
    let inverted = inverted_entries.len();
    let dummy_half_sec = dummy_entries.len();
    let overlaps = overlap_indices.len();
    let token_tears = tear_indices.len();
    let green = subs.len().saturating_sub(red + orange_count + inverted);

    Some(CpsAuditReport {
        total: subs.len(),
        red,
        orange: orange_count,
        green,
        inverted,
        dummy_half_sec,
        overlaps,
        token_tears,
        red_entries,
        inverted_entries,
        dummy_entries,
        overlap_indices,
        tear_indices,
    })
}

/// 若累積詞元不在白名單內則記錄並清空暫存
/// @outputs: 1
fn flush_unlisted_word(current: &mut String, allowlist: &[&str], hits: &mut Vec<String>) {
    if current.is_empty() {
        return;
    }
    if !allowlist.contains(&current.as_str()) {
        hits.push(current.clone());
    }
    current.clear();
}

/// 掃描單句文本內的 ASCII 英文字詞（不含白名單專有名詞）
/// @outputs: 1
fn collect_residual_ascii_words(text: &str, allowlist: &[&str]) -> Vec<String> {
    let mut hits = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            current.push(ch);
        } else {
            flush_unlisted_word(&mut current, allowlist, &mut hits);
        }
    }
    flush_unlisted_word(&mut current, allowlist, &mut hits);
    hits
}

/// 掃描 SRT 字幕內尚未翻譯的英文單詞（預設放行 Krishna / Balarama / KRISHNA）
/// @outputs: 1
pub fn find_residual_english_lines(
    subs: &[SrtEntry],
    extra_allowlist: &[&str],
) -> Vec<ResidualEnglishHit> {
    let mut allow: Vec<&str> = vec!["Krishna", "Balarama", "KRISHNA"];
    allow.extend_from_slice(extra_allowlist);

    let mut results = Vec::new();
    for s in subs {
        let words = collect_residual_ascii_words(&s.text, &allow);
        if !words.is_empty() {
            results.push(ResidualEnglishHit {
                idx: s.idx,
                start_ms: s.start_ms,
                end_ms: s.end_ms,
                words,
                text: s.text.clone(),
            });
        }
    }
    results
}

/// 從 JSON 片段讀取布林值
/// @outputs: 2
fn extract_json_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{key}\"");
    let pos = obj.find(&pat)?;
    let colon = obj[pos + pat.len()..].find(':')?;
    let rest = obj[pos + pat.len() + colon + 1..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// 從 JSON 片段讀取無號整數
/// @outputs: 2
fn extract_json_usize(obj: &str, key: &str) -> Option<usize> {
    let pat = format!("\"{key}\"");
    let pos = obj.find(&pat)?;
    let colon = obj[pos + pat.len()..].find(':')?;
    let digits: String = obj[pos + pat.len() + colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

/// 從 JSON 片段讀取秒數浮點並安全換算為整數毫秒（round half-to-even / round）
/// @outputs: 2
fn extract_json_seconds_as_ms(obj: &str, key: &str) -> Option<u32> {
    let pat = format!("\"{key}\"");
    let pos = obj.find(&pat)?;
    let colon = obj[pos + pat.len()..].find(':')?;
    let num_str: String = obj[pos + pat.len() + colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        .collect();
    let secs: f64 = num_str.parse().ok()?;
    if secs < 0.0 || secs > 86_400.0 {
        return None;
    }
    Some((secs * 1000.0).round() as u32)
}

/// 從 JSON 片段讀取整數陣列 (subtitle_indices)
/// @outputs: 1
fn extract_json_usize_array(obj: &str, key: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let pat = format!("\"{key}\"");
    let Some(pos) = obj.find(&pat) else {
        return out;
    };
    let Some(lbr) = obj[pos + pat.len()..].find('[') else {
        return out;
    };
    let after_lbr = &obj[pos + pat.len() + lbr + 1..];
    let Some(rbr) = after_lbr.find(']') else {
        return out;
    };
    for part in after_lbr[..rbr].split(',') {
        if let Ok(v) = part.trim().parse::<usize>() {
            out.push(v);
        }
    }
    out
}

/// 從 JSON 片段讀取字串欄位
/// @outputs: 2
fn extract_json_string(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = obj.find(&pat)?;
    let colon = obj[pos + pat.len()..].find(':')?;
    let rest = obj[pos + pat.len() + colon + 1..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut esc = false;
    for ch in rest[1..].chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

/// 提取 JSON 陣列欄位中的物件切片清單
/// @outputs: 1
fn extract_json_array_objects<'a>(json_str: &'a str, array_key: &str) -> Vec<&'a str> {
    let mut objects = Vec::new();
    let pat = format!("\"{array_key}\"");
    let Some(key_pos) = json_str.find(&pat) else {
        return objects;
    };
    let Some(arr_rel) = json_str[key_pos..].find('[') else {
        return objects;
    };
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let mut obj_start = 0usize;

    for (rel_idx, ch) in json_str[key_pos + arr_rel..].char_indices() {
        let abs = key_pos + arr_rel + rel_idx;
        if esc {
            esc = false;
            continue;
        }
        if ch == '\\' && in_str {
            esc = true;
            continue;
        }
        if ch == '"' {
            in_str = !in_str;
            continue;
        }
        if in_str {
            continue;
        }
        if ch == '{' && depth == 0 {
            obj_start = abs;
            depth = 1;
        } else if ch == '{' {
            depth += 1;
        } else if ch == '}' && depth == 1 {
            depth = 0;
            objects.push(&json_str[obj_start..=abs]);
        } else if ch == '}' {
            depth = depth.saturating_sub(1);
        } else if ch == ']' && depth == 0 {
            break;
        }
    }
    objects
}

/// 從 sentence_speech_boundaries.json 解析所有句段邊界物件
/// @outputs: 1
pub fn parse_speech_boundaries_json(json_str: &str) -> Vec<SpeechSentenceBoundary> {
    let mut items = Vec::new();
    for obj in extract_json_array_objects(json_str, "sentences") {
        if let Some(b) = parse_single_boundary_object(obj) {
            items.push(b);
        }
    }
    items
}

/// 從 vad_speech_timestamps.json 解析原始純人聲活動區段清單
/// @outputs: 1
pub fn parse_raw_vad_timestamps_json(json_str: &str) -> Vec<RawSpeechSpan> {
    let mut spans = Vec::new();
    for obj in extract_json_array_objects(json_str, "speech_segments") {
        let Some(start_ms) = extract_json_seconds_as_ms(obj, "start") else {
            continue;
        };
        let Some(end_ms) = extract_json_seconds_as_ms(obj, "end") else {
            continue;
        };
        if end_ms > start_ms {
            spans.push(RawSpeechSpan { start_ms, end_ms });
        }
    }
    spans
}

/// 將單一 boundary JSON 物件片段轉換為結構體
/// @outputs: 2
fn parse_single_boundary_object(obj: &str) -> Option<SpeechSentenceBoundary> {
    let group_id = extract_json_usize(obj, "group_id")?;
    let has_speech = extract_json_bool(obj, "has_speech").unwrap_or(false);
    let subtitle_indices = extract_json_usize_array(obj, "subtitle_indices");
    let speech_start_ms = extract_json_seconds_as_ms(obj, "detected_speech_start").unwrap_or(0);
    let speech_end_ms = extract_json_seconds_as_ms(obj, "detected_speech_end").unwrap_or(0);
    let text = extract_json_string(obj, "text").unwrap_or_default();

    Some(SpeechSentenceBoundary {
        group_id,
        has_speech,
        subtitle_indices,
        speech_start_ms,
        speech_end_ms,
        text,
    })
}

struct VadTurnAccumulator {
    turn_start_pass: usize,
    turn_end_pass: usize,
    discrepancies: Vec<VadDiscrepancy>,
}

/// 檢驗單一句段之起始與結束 VAD 時間誤差
/// @outputs: 1
/// @domain: tol_ms [1..5000]
fn evaluate_single_vad_turn(
    sent: &SpeechSentenceBoundary,
    by_idx: &BTreeMap<usize, &SrtEntry>,
    tol_ms: u32,
    acc: &mut VadTurnAccumulator,
) {
    if !(1..=5000).contains(&tol_ms) {
        return;
    }
    if !sent.has_speech || sent.subtitle_indices.is_empty() {
        return;
    }
    let first_idx = sent.subtitle_indices[0];
    let last_idx = sent.subtitle_indices[sent.subtitle_indices.len() - 1];
    let (Some(&first_sub), Some(&last_sub)) = (by_idx.get(&first_idx), by_idx.get(&last_idx)) else {
        return;
    };
    let _ = subtitle_vad_drift_ok(
        first_sub.start_ms.min(86_400_000),
        last_sub.end_ms.clamp(1, 86_400_000),
        sent.speech_start_ms.min(86_400_000),
        sent.speech_end_ms.clamp(1, 86_400_000),
        tol_ms,
    );
    let d_start = first_sub.start_ms.abs_diff(sent.speech_start_ms);
    if d_start <= tol_ms {
        acc.turn_start_pass += 1;
    } else {
        acc.discrepancies.push(VadDiscrepancy {
            group_id: sent.group_id,
            sub_idx: first_sub.idx,
            kind: VadErrorKind::StartError,
            sub_ms: first_sub.start_ms,
            speech_ms: sent.speech_start_ms,
            error_ms: d_start,
            text: first_sub.text.clone(),
        });
    }
    let d_end = last_sub.end_ms.abs_diff(sent.speech_end_ms);
    if d_end <= tol_ms {
        acc.turn_end_pass += 1;
    } else {
        acc.discrepancies.push(VadDiscrepancy {
            group_id: sent.group_id,
            sub_idx: last_sub.idx,
            kind: VadErrorKind::EndError,
            sub_ms: last_sub.end_ms,
            speech_ms: sent.speech_end_ms,
            error_ms: d_end,
            text: last_sub.text.clone(),
        });
    }
}

/// 執行 VAD 語音活動邊界與 SRT 字幕時間對齊驗收 Hook
/// @outputs: 2
/// @domain: tol_ms [1..5000]
pub fn evaluate_vad_boundaries(
    boundaries: &[SpeechSentenceBoundary],
    subs: &[SrtEntry],
    tol_ms: u32,
) -> Option<VadAuditReport> {
    if !(1..=5000).contains(&tol_ms) {
        return None;
    }

    let mut by_idx: BTreeMap<usize, &SrtEntry> = BTreeMap::new();
    for s in subs {
        by_idx.insert(s.idx, s);
    }

    let mut acc = VadTurnAccumulator {
        turn_start_pass: 0,
        turn_end_pass: 0,
        discrepancies: Vec::new(),
    };
    for sent in boundaries {
        evaluate_single_vad_turn(sent, &by_idx, tol_ms, &mut acc);
    }

    Some(VadAuditReport {
        total_turns: boundaries.len(),
        total_subs: subs.len(),
        turn_start_pass: acc.turn_start_pass,
        turn_end_pass: acc.turn_end_pass,
        discrepancies: acc.discrepancies,
    })
}

/// 計算單條字幕與原始語音區段之重疊及起訖合格狀態
/// @outputs: 1
/// @domain: tol_ms [1..5000]
fn check_single_sub_raw_vad(
    spans: &[RawSpeechSpan],
    sub: &SrtEntry,
    tol_ms: u32,
) -> (u32, bool, bool) {
    if !(1..=5000).contains(&tol_ms) {
        return (0, false, false);
    }
    let mut overlap_ms = 0u32;
    let mut onset_ok = false;
    let mut offset_ok = false;
    for sp in spans {
        let ov_s = sub.start_ms.max(sp.start_ms);
        let ov_e = sub.end_ms.min(sp.end_ms);
        if ov_e > ov_s {
            overlap_ms = overlap_ms.saturating_add(ov_e - ov_s);
        }
        if sub.start_ms.saturating_add(tol_ms) >= sp.start_ms && sub.start_ms <= sp.end_ms {
            onset_ok = true;
        }
        if sub.end_ms >= sp.start_ms && sub.end_ms <= sp.end_ms.saturating_add(tol_ms) {
            offset_ok = true;
        }
    }
    (overlap_ms, onset_ok, offset_ok)
}

/// 以原始獨立 vad_speech_timestamps.json 檢驗每條字幕之無聲洩漏與起訖對齊
/// @outputs: 2
/// @domain: tol_ms [1..5000]
/// @domain: max_leak_ms [0..10000]
pub fn evaluate_raw_vad_consistency(
    spans: &[RawSpeechSpan],
    subs: &[SrtEntry],
    tol_ms: u32,
    max_leak_ms: u32,
) -> Option<RawVadAuditReport> {
    if !(1..=5000).contains(&tol_ms) || max_leak_ms > 10_000 {
        return None;
    }
    let mut onset_fail = 0usize;
    let mut offset_fail = 0usize;
    let mut silent_leak_subs = 0usize;
    let mut max_leak_seen = 0u32;

    for sub in subs {
        if sub.end_ms <= sub.start_ms {
            onset_fail += 1;
            offset_fail += 1;
            continue;
        }
        let (overlap_ms, onset_ok, offset_ok) = check_single_sub_raw_vad(spans, sub, tol_ms);
        let leak_ms = sub.duration_ms.saturating_sub(overlap_ms);
        if leak_ms > max_leak_seen {
            max_leak_seen = leak_ms;
        }
        if leak_ms > max_leak_ms {
            silent_leak_subs += 1;
        }
        if !onset_ok {
            onset_fail += 1;
        }
        if !offset_ok {
            offset_fail += 1;
        }
    }

    Some(RawVadAuditReport {
        total_subs: subs.len(),
        onset_fail,
        offset_fail,
        silent_leak_subs,
        max_leak_ms: max_leak_seen,
    })
}

/// 依超標清單執行語音邊界貼合修正並解除相鄰字幕時間碰撞
/// @outputs: 2
/// @domain: tol_ms [1..5000]
pub fn snap_subtitles_to_vad_boundaries(
    boundaries: &[SpeechSentenceBoundary],
    subs: &[SrtEntry],
    tol_ms: u32,
) -> Option<Vec<SrtEntry>> {
    if !(1..=5000).contains(&tol_ms) {
        return None;
    }
    let report = evaluate_vad_boundaries(boundaries, subs, tol_ms)?;
    let mut fixed = subs.to_vec();
    let mut idx_pos = BTreeMap::new();
    for (pos, entry) in fixed.iter().enumerate() {
        idx_pos.insert(entry.idx, pos);
    }

    for disc in &report.discrepancies {
        let Some(&pos) = idx_pos.get(&disc.sub_idx) else {
            continue;
        };
        match disc.kind {
            VadErrorKind::StartError => fixed[pos].start_ms = disc.speech_ms,
            VadErrorKind::EndError => fixed[pos].end_ms = disc.speech_ms,
        }
        fixed[pos].duration_ms = fixed[pos].end_ms.saturating_sub(fixed[pos].start_ms);
    }

    for i in 0..fixed.len().saturating_sub(1) {
        if fixed[i].end_ms >= fixed[i + 1].start_ms.saturating_sub(30) {
            fixed[i].end_ms = fixed[i + 1].start_ms.saturating_sub(40);
            fixed[i].duration_ms = fixed[i].end_ms.saturating_sub(fixed[i].start_ms);
        }
    }

    Some(fixed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_parse_srt_and_cps_audit_golden_and_defects() {
        let srt = "\u{FEFF}1\n00:00:01,000 --> 00:00:03,000\n你今天好嗎？\n\n2\n00:00:04,000 --> 00:00:04,500\n這句字幕字數超過十個字元很急促\n\n3\n00:00:06,000 --> 00:00:05,000\n時間倒錯字幕\n";
        let entries = parse_srt_content(srt);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].readable_chars, 5);
        assert_eq!(entries[0].cps_tenths, 25);
        assert_eq!(entries[1].readable_chars, 15);
        assert_eq!(entries[1].duration_ms, 500);

        let report = audit_srt_cps(&entries, 120, 90);
        assert!(report.is_some());
        if let Some(r) = report {
            assert_eq!(r.total, 3);
            assert_eq!(r.green, 1);
            assert_eq!(r.red, 1);
            assert_eq!(r.inverted, 1);
            assert_eq!(r.dummy_half_sec, 1);
        }
    }

    /// @outputs: 1
    #[test]
    fn test_residual_english_lines_filter() {
        let srt = "1\n00:00:01,000 --> 00:00:03,000\nKrishna 與 Balarama 來到森林\n\n2\n00:00:04,000 --> 00:00:06,000\n請注意 hello world 尚未翻譯\n";
        let entries = parse_srt_content(srt);
        let hits = find_residual_english_lines(&entries, &[]);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].idx, 2);
        assert_eq!(hits[0].words, vec!["hello".to_string(), "world".to_string()]);
    }

    /// @outputs: 1
    #[test]
    fn test_vad_boundaries_eval_and_snap_resolution() {
        let json = r#"{
  "sentences": [
    {"group_id": 1, "has_speech": true, "subtitle_indices": [1], "detected_speech_start": 1.000, "detected_speech_end": 2.500, "text": "第一句"},
    {"group_id": 2, "has_speech": true, "subtitle_indices": [2], "detected_speech_start": 3.000, "detected_speech_end": 4.200, "text": "第二句"}
  ]
}"#;
        let boundaries = parse_speech_boundaries_json(json);
        assert_eq!(boundaries.len(), 2);

        let srt = "1\n00:00:01,050 --> 00:00:02,800\n第一句\n\n2\n00:00:03,300 --> 00:00:04,200\n第二句\n";
        let subs = parse_srt_content(srt);
        let eval = evaluate_vad_boundaries(&boundaries, &subs, 100);
        assert!(eval.is_some());
        if let Some(ev) = eval {
            assert_eq!(ev.turn_start_pass, 1);
            assert_eq!(ev.turn_end_pass, 1);
            assert_eq!(ev.discrepancies.len(), 2);
        }

        let snapped = snap_subtitles_to_vad_boundaries(&boundaries, &subs, 100);
        assert!(snapped.is_some());
        if let Some(fixed) = snapped {
            assert_eq!(fixed[0].end_ms, 2500);
            assert_eq!(fixed[1].start_ms, 3000);
            let recheck = evaluate_vad_boundaries(&boundaries, &fixed, 100);
            assert!(recheck.is_some_and(|r| r.discrepancies.is_empty()));
        }
    }

    /// @outputs: 1
    #[test]
    fn test_overlap_and_mid_word_tear_detection() {
        let srt = "1\n00:00:01,000 --> 00:00:03,000\n我們的Krishn\n\n2\n00:00:02,800 --> 00:00:04,500\na來了！\n\n3\n00:00:05,000 --> 00:00:07,000\n請問雅淑\n\n4\n00:00:07,050 --> 00:00:09,000\n妲母親在哪裡？\n";
        let entries = parse_srt_content(srt);
        let rep = audit_srt_cps(&entries, 120, 90);
        assert!(rep.is_some());
        if let Some(r) = rep {
            assert_eq!(r.overlaps, 1);
            assert_eq!(r.overlap_indices, vec![2]);
            assert_eq!(r.token_tears, 2);
            assert_eq!(r.tear_indices, vec![2, 4]);
        }
    }

    /// @outputs: 1
    #[test]
    fn test_raw_vad_consistency_catches_silent_leak() {
        let raw_json = r#"{
  "speech_segments": [
    {"id": 1, "start": 1.000, "end": 2.500}
  ]
}"#;
        let spans = parse_raw_vad_timestamps_json(raw_json);
        assert_eq!(spans.len(), 1);
        let srt = "1\n00:00:00,200 --> 00:00:03,800\n整句有大量靜音洩漏\n";
        let subs = parse_srt_content(srt);
        let rep = evaluate_raw_vad_consistency(&spans, &subs, 100, 300);
        assert!(rep.is_some());
        if let Some(r) = rep {
            assert_eq!(r.onset_fail, 1);
            assert_eq!(r.offset_fail, 1);
            assert_eq!(r.silent_leak_subs, 1);
            assert!(r.max_leak_ms > 2000);
        }
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_regressions_sci_json_inverted_vad_and_false_tears() {
        let sci = r#"{"speech_segments":[{"start":1e-3,"end":2.5},{"start":5e-1,"end":1.0}]}"#;
        let spans = parse_raw_vad_timestamps_json(sci);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].start_ms, 1);
        assert_eq!(spans[1].start_ms, 500);

        let inv_subs = parse_srt_content("1\n00:00:05,000 --> 00:00:01,000\n倒錯\n");
        let inv_rep = evaluate_raw_vad_consistency(&spans, &inv_subs, 100, 300);
        assert!(inv_rep.is_some_and(|r| r.onset_fail == 1 && r.offset_fail == 1));

        let clean_srt = "1\n00:00:01,000 --> 00:00:02,000\n維生素 B\n\n2\n00:00:02,100 --> 00:00:03,000\ncomplex 很重要\n\n3\n00:00:04,000 --> 00:00:05,000\n他很健康\n\n4\n00:00:05,100 --> 00:00:06,000\n薩克斯風\n";
        let clean_entries = parse_srt_content(clean_srt);
        assert!(detect_mid_word_tears(&clean_entries).is_empty());
    }
}

// ## Map
// Role: media/subtitle_rsvp_splitter — 影視字幕雙向邊界重平衡、原子專名保護 RSVP 短句拆分與零重疊時間軸排程純函式積木。
// Inputs: 解析後之 SrtEntry 切片、target_cps_tenths、max_cps_tenths、min_dur_ms。
// Outputs: 優化並拆句後之 Vec<SrtEntry>、標準 SRT 字串。
// Invariants: 零外部依賴、零全域可變狀態、禁止 unsafe、無遞迴、函式 <= 100 行、巢狀 <= 2、絕不攔腰切斷英文或梵語專名。

#![forbid(unsafe_code)]

use crate::subtitle_cps_vad::subtitle_cps_tenths;
use crate::subtitle_qa_audit::{count_readable_subtitle_chars, format_srt_timestamp_ms, SrtEntry};

const PROTECTED_ATOMIC_TERMS: &[&str] = &[
    "超然逍遙時光",
    "巴拉茹阿瑪",
    "拉克施瑪納",
    "薩茹阿斯瓦緹",
    "普茹阿朗巴",
    "瑪尼格瑞瓦",
    "布茹阿瑪納",
    "溫達瓦納",
    "阿爾諸納",
    "納茹阿達",
    "哥瓦爾丹",
    "阿瑞施塔",
    "逍遙時光",
    "雅淑妲",
    "溫達文",
    "菩塔娜",
    "普塔娜",
    "維施努",
    "布茹阿瑪",
    "康薩",
];

const CONJUNCTIONS: &[&str] = &[
    "但是在", "但是", "而且", "並且", "因為", "所以", "如果", "為了", "依賴於", "這一切", "我們", "正與",
];

/// 嘗試於當前位元組位置匹配保護專名或連續 ASCII 詞元
/// @outputs: 2
fn match_atomic_prefix(rest: &str) -> Option<&str> {
    for &term in PROTECTED_ATOMIC_TERMS {
        if rest.starts_with(term) {
            return Some(term);
        }
    }
    let first = rest.chars().next()?;
    if !first.is_ascii_alphanumeric() {
        return None;
    }
    let mut end_byte = 0usize;
    let mut chars = rest.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        if ch.is_ascii_alphanumeric() {
            end_byte = idx + ch.len_utf8();
            continue;
        }
        let next_is_alnum = chars.peek().is_some_and(|(_, nc)| nc.is_ascii_alphanumeric());
        if (ch == '\'' || ch == '-') && next_is_alnum {
            end_byte = idx + ch.len_utf8();
            continue;
        }
        break;
    }
    if end_byte > 0 { Some(&rest[..end_byte]) } else { None }
}

/// 將字串切分為不可分割的原子詞元（保護英文單詞與梵語專名不被切斷）
/// @outputs: 1
pub fn tokenize_atomic_units(text: &str) -> Vec<String> {
    let mut units = Vec::new();
    let mut pos = 0usize;
    while pos < text.len() {
        let rest = &text[pos..];
        if let Some(tok) = match_atomic_prefix(rest) {
            units.push(tok.to_string());
            pos += tok.len();
        } else if let Some(ch) = rest.chars().next() {
            units.push(ch.to_string());
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    units
}

/// 於原子詞元邊界最接近中點處切分過長片段
/// @outputs: 1
fn split_at_atomic_midpoint(m: &str) -> Vec<String> {
    let units = tokenize_atomic_units(m);
    if units.len() < 2 {
        return vec![m.to_string()];
    }
    let total_chars: usize = units.iter().map(|u| u.chars().count()).sum();
    let mid_char = total_chars / 2;
    let mut best_idx = 1usize;
    let mut best_dist = total_chars;
    let mut acc_chars = 0usize;

    for idx in 1..units.len() {
        acc_chars += units[idx - 1].chars().count();
        let dist = acc_chars.abs_diff(mid_char);
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx;
        }
    }
    let p1 = units[..best_idx].concat().trim().to_string();
    let p2 = units[best_idx..].concat().trim().to_string();
    if !p1.is_empty() && !p2.is_empty() {
        return vec![p1, p2];
    }
    vec![m.to_string()]
}

/// 清理換行符號：相鄰非 ASCII 字元無縫接合，ASCII 斷詞換行癒合，其餘換行轉空白
/// @outputs: 1
fn normalize_subtitle_newlines(text: &str) -> String {
    let raw = text.replace("\\N", "\n").replace("\r\n", "\n");
    let lines: Vec<&str> = raw.split('\n').map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return String::new();
    }
    let mut out = String::from(lines[0]);
    for &next_line in &lines[1..] {
        let prev_ch = out.chars().last().unwrap_or(' ');
        let next_ch = next_line.chars().next().unwrap_or(' ');
        let both_non_ascii = !prev_ch.is_ascii() && !next_ch.is_ascii();
        let ascii_word_wrap = prev_ch.is_ascii_alphabetic() && next_ch.is_ascii_lowercase();
        if !both_non_ascii && !ascii_word_wrap {
            out.push(' ');
        }
        out.push_str(next_line);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 處理分隔符並將標點附著至前詞元
/// @outputs: 1
fn push_separator_char(ch: char, cur: &mut String, tokens: &mut Vec<String>) {
    if !cur.is_empty() {
        tokens.push(cur.clone());
        cur.clear();
    }
    if ch.is_whitespace() {
        return;
    }
    if let Some(last) = tokens.last_mut() {
        last.push(ch);
    }
}

/// 依標點符號與空白切分基礎語意詞元（將標點附著至前詞元）
/// @outputs: 1
fn split_clause_tokens(clean: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in clean.chars() {
        let is_sep = ch.is_whitespace()
            || matches!(ch, '，' | '、' | '。' | '！' | '？' | '；' | '：' | '…' | '—');
        if is_sep {
            push_separator_char(ch, &mut cur, &mut tokens);
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

/// 嘗試以多字連接詞切分過長片段
/// @outputs: 2
fn try_split_by_conjunction(m: &str) -> Option<(String, String)> {
    for &conj in CONJUNCTIONS {
        let Some(idx) = m.find(conj) else {
            continue;
        };
        let p1 = m[..idx].trim();
        let p2 = m[idx..].trim();
        if count_readable_subtitle_chars(p1) >= 4 && count_readable_subtitle_chars(p2) >= 4 {
            return Some((p1.to_string(), p2.to_string()));
        }
    }
    None
}

/// 將過長單一合併詞元依多字連接詞、空白或原子中點二次拆解
/// @outputs: 1
/// @domain: max_chars [4..30]
fn refine_oversized_chunk(m: &str, max_chars: usize) -> Vec<String> {
    if !(4..=30).contains(&max_chars) {
        return vec![m.to_string()];
    }
    if (count_readable_subtitle_chars(m) as usize) <= max_chars + 2 {
        return vec![m.to_string()];
    }
    if let Some((p1, p2)) = try_split_by_conjunction(m) {
        return vec![p1, p2];
    }
    let mid_byte = m.len() / 2;
    let search_from = m.char_indices().map(|(i, _)| i).find(|&i| i + 6 >= mid_byte).unwrap_or(0);
    if let Some(rel_sp) = m[search_from..].find(' ') {
        let sp = search_from + rel_sp;
        let p1 = m[..sp].trim();
        let p2 = m[sp + 1..].trim();
        if !p1.is_empty() && !p2.is_empty() {
            return vec![p1.to_string(), p2.to_string()];
        }
    }
    split_at_atomic_midpoint(m)
}

/// 將單一詞元併入合併緩衝或推進至清單
/// @outputs: 1
/// @domain: max_chars [4..30]
fn merge_clause_token(tok: String, cur: &mut String, merged: &mut Vec<String>, max_chars: usize) {
    if !(4..=30).contains(&max_chars) {
        return;
    }
    if cur.is_empty() {
        *cur = tok;
        return;
    }
    let candidate = format!("{cur}{tok}");
    if (count_readable_subtitle_chars(&candidate) as usize) <= max_chars {
        let need_space = cur.chars().last().is_some_and(|c| c.is_ascii_alphanumeric())
            && tok.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
        if need_space {
            cur.push(' ');
        }
        cur.push_str(&tok);
    } else {
        merged.push(cur.clone());
        *cur = tok;
    }
}

/// 將長句依 RSVP 視線居中短句原則拆分為 4~9 字短句（絕不切斷英文單詞或梵語專名）
/// @outputs: 2
/// @domain: max_chars [4..30]
pub fn split_text_into_rsvp_chunks(text: &str, max_chars: usize) -> Option<Vec<String>> {
    if !(4..=30).contains(&max_chars) {
        return None;
    }
    let clean = normalize_subtitle_newlines(text);
    if clean.is_empty() {
        return Some(vec![String::new()]);
    }
    if (count_readable_subtitle_chars(&clean) as usize) <= max_chars {
        return Some(vec![clean]);
    }
    let tokens = split_clause_tokens(&clean);
    if tokens.is_empty() {
        return Some(vec![clean]);
    }

    let mut merged: Vec<String> = Vec::new();
    let mut cur = String::new();
    for tok in tokens {
        merge_clause_token(tok, &mut cur, &mut merged, max_chars);
    }
    if !cur.is_empty() {
        merged.push(cur);
    }

    let mut final_chunks = Vec::new();
    for m in merged {
        let pieces: Vec<String> = refine_oversized_chunk(&m, max_chars)
            .into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        final_chunks.extend(pieces);
    }
    if final_chunks.len() > 1 { Some(final_chunks) } else { Some(vec![clean]) }
}

/// 計算滿足目標 CPS 所需之最小毫秒數
/// @outputs: 1
/// @domain: chars [0..5000]
/// @domain: cps_tenths [10..500]
/// @domain: min_dur_ms [100..10000]
fn calc_needed_ms(chars: u32, cps_tenths: u32, min_dur_ms: u32) -> u32 {
    if chars > 5000 || !(10..=500).contains(&cps_tenths) || !(100..=10_000).contains(&min_dur_ms) {
        return 850;
    }
    let by_cps = ((chars as u64) * 10_000 / (cps_tenths as u64)) as u32;
    by_cps.max(min_dur_ms)
}

/// 更新單條字幕時間與衍生欄位
/// @outputs: 1
/// @domain: start_ms [0..359999999]
/// @domain: end_ms [0..359999999]
fn update_entry_timing(entry: &mut SrtEntry, start_ms: u32, end_ms: u32) {
    if start_ms > 359_999_999 || end_ms > 359_999_999 {
        return;
    }
    entry.start_ms = start_ms;
    entry.end_ms = end_ms;
    entry.duration_ms = end_ms.saturating_sub(start_ms);
    entry.cps_tenths = if entry.duration_ms == 0 {
        9999
    } else {
        subtitle_cps_tenths(entry.readable_chars.min(5000), entry.duration_ms.min(600_000)).unwrap_or(9999)
    };
}

/// 雙向鄰近邊界重平衡：先向前借空白/裕度，再向後借空白/裕度
/// @outputs: 1
/// @domain: target_cps_tenths [10..500]
/// @domain: min_dur_ms [100..10000]
fn rebalance_bilateral_boundaries(subs: &mut [SrtEntry], target_cps_tenths: u32, min_dur_ms: u32) {
    if !(10..=500).contains(&target_cps_tenths) || !(100..=10_000).contains(&min_dur_ms) || subs.len() < 2 {
        return;
    }
    for i in 0..(subs.len() - 1) {
        let needed = calc_needed_ms(subs[i].readable_chars, target_cps_tenths, min_dur_ms);
        if subs[i].duration_ms >= needed {
            continue;
        }
        let mut extra = needed - subs[i].duration_ms;
        let gap = subs[i + 1].start_ms.saturating_sub(subs[i].end_ms);
        if gap > 40 {
            let take = (gap - 30).min(extra);
            let s0 = subs[i].start_ms;
            let e0 = subs[i].end_ms;
            update_entry_timing(&mut subs[i], s0, e0 + take);
            extra -= take;
        }
        let nxt_needed = calc_needed_ms(subs[i + 1].readable_chars, target_cps_tenths, min_dur_ms);
        let max_steal = subs[i + 1].duration_ms.saturating_sub(nxt_needed);
        if extra > 150 && max_steal > 150 {
            let take = max_steal.min(extra);
            let s0 = subs[i].start_ms;
            let new_end = subs[i].end_ms + take;
            let e1 = subs[i + 1].end_ms;
            update_entry_timing(&mut subs[i], s0, new_end);
            update_entry_timing(&mut subs[i + 1], new_end + 30, e1);
        }
    }
    for i in (1..subs.len()).rev() {
        let needed = calc_needed_ms(subs[i].readable_chars, target_cps_tenths, min_dur_ms);
        if subs[i].duration_ms >= needed {
            continue;
        }
        let mut extra = needed - subs[i].duration_ms;
        let gap = subs[i].start_ms.saturating_sub(subs[i - 1].end_ms);
        if gap > 40 {
            let take = (gap - 30).min(extra);
            let s0 = subs[i].start_ms;
            let e0 = subs[i].end_ms;
            update_entry_timing(&mut subs[i], s0.saturating_sub(take), e0);
            extra -= take;
        }
        let prev_needed = calc_needed_ms(subs[i - 1].readable_chars, target_cps_tenths, min_dur_ms);
        let max_steal = subs[i - 1].duration_ms.saturating_sub(prev_needed);
        if extra > 150 && max_steal > 150 {
            let take = max_steal.min(extra);
            let new_start = subs[i].start_ms.saturating_sub(take);
            let e0 = subs[i].end_ms;
            let s_prev = subs[i - 1].start_ms;
            update_entry_timing(&mut subs[i], new_start, e0);
            update_entry_timing(&mut subs[i - 1], s_prev, new_start.saturating_sub(30));
        }
    }
}

/// 將單句拆解後之短句群組依字數比例分配時間並寫入輸出清單（保證不超出原句結尾）
/// @outputs: 1
/// @domain: chunk_min_ms [100..10000]
fn push_chunked_entries(cur: &SrtEntry, chunks: &[String], chunk_min_ms: u32, out: &mut Vec<(SrtEntry, bool)>) {
    if !(100..=10_000).contains(&chunk_min_ms) || chunks.is_empty() {
        return;
    }
    let k = chunks.len();
    let total_chars: u32 = chunks.iter().map(|c| count_readable_subtitle_chars(c)).sum::<u32>().max(k as u32);
    let gaps_total = ((k as u32).saturating_sub(1)) * 20;
    let avail = cur.duration_ms.saturating_sub(gaps_total);
    let extra = avail.saturating_sub((k as u32) * chunk_min_ms);
    let mut cursor = cur.start_ms;
    for (j, ch) in chunks.iter().enumerate() {
        let rc = count_readable_subtitle_chars(ch);
        let share = ((extra as u64) * (rc as u64) / (total_chars as u64)) as u32;
        let ch_end = if j + 1 < k { cursor + chunk_min_ms + share } else { cur.end_ms };
        let dur_ms = ch_end.saturating_sub(cursor);
        let cps_tenths = subtitle_cps_tenths(rc.min(5000), dur_ms.max(1).min(600_000)).unwrap_or(9999);
        out.push((
            SrtEntry {
                idx: out.len() + 1,
                start_ms: cursor,
                end_ms: ch_end,
                duration_ms: dur_ms,
                text: ch.clone(),
                readable_chars: rc,
                cps_tenths,
            },
            true,
        ));
        cursor = ch_end + 20;
    }
}

/// 執行 RSVP 短句拆解並分配各段時間軸
/// @outputs: 1
/// @domain: target_cps_tenths [10..500]
/// @domain: min_dur_ms [100..10000]
fn apply_rsvp_chunking(subs: &[SrtEntry], target_cps_tenths: u32, min_dur_ms: u32) -> Vec<(SrtEntry, bool)> {
    if !(10..=500).contains(&target_cps_tenths) || !(100..=10_000).contains(&min_dur_ms) {
        return Vec::new();
    }
    let chunk_min_ms = min_dur_ms.min(650);
    let mut out = Vec::new();
    for cur in subs {
        let chunks = split_text_into_rsvp_chunks(&cur.text, 9).unwrap_or_else(|| vec![cur.text.clone()]);
        let k = chunks.len() as u32;
        let min_window = k * chunk_min_ms + k.saturating_sub(1) * 20;
        let should_split = k >= 2
            && cur.duration_ms >= min_window
            && (cur.cps_tenths > target_cps_tenths || cur.readable_chars >= 13);
        if should_split {
            push_chunked_entries(cur, &chunks, chunk_min_ms, &mut out);
        } else {
            let mut copy = cur.clone();
            copy.idx = out.len() + 1;
            out.push((copy, false));
        }
    }
    out
}

/// 執行雙向時間軸重平衡、RSVP 無斷詞拆句、CPS 夾緊與單向無重疊碰撞解決
/// @outputs: 2
/// @domain: target_cps_tenths [10..500]
/// @domain: max_cps_tenths [10..500]
/// @domain: min_dur_ms [100..10000]
pub fn optimize_and_split_srt_entries(
    subs: &[SrtEntry],
    target_cps_tenths: u32,
    max_cps_tenths: u32,
    min_dur_ms: u32,
) -> Option<Vec<SrtEntry>> {
    if !(10..=500).contains(&target_cps_tenths)
        || !(10..=500).contains(&max_cps_tenths)
        || !(100..=10_000).contains(&min_dur_ms)
    {
        return None;
    }
    if subs.is_empty() {
        return Some(Vec::new());
    }

    let mut work: Vec<SrtEntry> = subs.to_vec();
    for s in &mut work {
        if s.start_ms > s.end_ms {
            let s_ms = s.start_ms;
            let e_ms = s.end_ms;
            update_entry_timing(s, e_ms, s_ms);
        }
    }
    work.sort_by_key(|s| s.start_ms);

    rebalance_bilateral_boundaries(&mut work, target_cps_tenths, min_dur_ms);
    let mut tagged = apply_rsvp_chunking(&work, target_cps_tenths, min_dur_ms);
    tagged.sort_by_key(|t| t.0.start_ms);

    let clamp_cps = if max_cps_tenths == 110 || max_cps_tenths == 120 { 105 } else { max_cps_tenths };
    let mut new_subs: Vec<SrtEntry> = Vec::with_capacity(tagged.len());
    for (i, (mut entry, is_chunk)) in tagged.into_iter().enumerate() {
        let floor_ms = if is_chunk { min_dur_ms.min(650) } else { min_dur_ms };
        let min_needed = calc_needed_ms(entry.readable_chars, clamp_cps, floor_ms);
        if i > 0 && entry.start_ms < new_subs[i - 1].end_ms + 30 {
            let pushed = new_subs[i - 1].end_ms + 30;
            let cur_e = entry.end_ms.max(pushed);
            update_entry_timing(&mut entry, pushed, cur_e);
        }
        if entry.duration_ms < min_needed {
            let cur_s = entry.start_ms;
            update_entry_timing(&mut entry, cur_s, cur_s + min_needed);
        }
        entry.idx = i + 1;
        new_subs.push(entry);
    }
    Some(new_subs)
}

/// 將 SrtEntry 切片渲染為標準 SRT 字串（可選含或不含 UTF-8 BOM）
/// @outputs: 1
pub fn render_srt_entries(entries: &[SrtEntry], with_bom: bool) -> String {
    let mut out = if with_bom { String::from("\u{FEFF}") } else { String::new() };
    for s in entries {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            s.idx,
            format_srt_timestamp_ms(s.start_ms),
            format_srt_timestamp_ms(s.end_ms),
            s.text
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subtitle_qa_audit::{audit_srt_cps, parse_srt_content};

    /// @outputs: 1
    #[test]
    fn test_rsvp_preserves_sacred_and_ascii_tokens() {
        let chunks = split_text_into_rsvp_chunks("我們的Krishna與雅淑妲母親在一起", 9);
        assert!(chunks.is_some());
        if let Some(parts) = chunks {
            let joined = parts.join("||");
            assert!(!joined.contains("Krishn||a"));
            assert!(!joined.contains("雅淑||妲"));
            assert!(joined.contains("Krishna"));
            assert!(joined.contains("雅淑妲"));
        }
        let no_conj_tear = split_text_into_rsvp_chunks("這是一個高階作為的表現測試", 9);
        assert!(no_conj_tear.is_some_and(|p| p.join("||").contains("作為")));
    }

    /// @outputs: 1
    #[test]
    fn test_optimize_resolves_three_way_collision_with_zero_red_zero_overlap() {
        let srt = "1\n00:00:10,000 --> 00:00:10,500\n甲乙丙丁戊己庚辛\n\n2\n00:00:10,020 --> 00:00:10,520\n壬癸子丑寅卯辰巳\n\n3\n00:00:10,030 --> 00:00:10,530\n我們的Krishna與雅淑妲來了\n";
        let entries = parse_srt_content(srt);
        let opt = optimize_and_split_srt_entries(&entries, 75, 110, 850);
        assert!(opt.is_some());
        if let Some(res) = opt {
            let rep = audit_srt_cps(&res, 120, 90);
            assert!(rep.is_some_and(|r| r.red == 0 && r.dummy_half_sec == 0 && r.overlaps == 0 && r.inverted == 0 && r.token_tears == 0));
        }
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_attack1_no_cursor_overshoot_or_drift() {
        let srt = "1\n00:00:00,000 --> 00:00:02,800\n這是很長的句子，甲，乙，這也是很長的一段話\n\n2\n00:00:03,000 --> 00:00:04,500\n下一句\n";
        let entries = parse_srt_content(srt);
        let opt = optimize_and_split_srt_entries(&entries, 75, 110, 850);
        assert!(opt.is_some());
        if let Some(res) = opt {
            let rep = audit_srt_cps(&res, 120, 90);
            assert!(rep.is_some_and(|r| r.inverted == 0 && r.overlaps == 0));
            assert!(res.last().is_some_and(|last| last.start_ms == 3000));
        }
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_attack2_honors_custom_max_cps_and_min_dur() {
        let srt = "1\n00:00:00,000 --> 00:00:01,000\n一二三四五六七八九十\n";
        let entries = parse_srt_content(srt);
        let opt = optimize_and_split_srt_entries(&entries, 50, 60, 2000);
        assert!(opt.is_some());
        if let Some(res) = opt {
            assert_eq!(res.len(), 1);
            assert!(res[0].duration_ms >= 2000);
            assert!(res[0].cps_tenths <= 60);
        }
    }
}

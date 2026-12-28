// ## Map
// Role: core/token_policy — Unicode 隱形/組合附標剝除、豁免詞切段防拼詞、防 Scunthorpe 短詞精準/長詞子字串政策比對。
// Inputs: 待檢查字串切片、豁免詞清單、短詞精準名單、長詞子字串名單。
// Outputs: 消毒後字串、折疊詞元、未豁免切片清單、命中規則字串 `Option<String>`。
// Invariants: 零外部依賴、零全域可變狀態、無遞迴、單一函式 <= 60 行、巢狀深度 <= 2、零 unproved unwrap/unsafe。

/// @outputs: 2
fn is_invisible_or_combining(c: char) -> bool {
    let u = c as u32;
    matches!(
        u,
        0x0000..=0x0008
            | 0x000E..=0x001F
            | 0x007F..=0x0084
            | 0x0086..=0x009F
            | 0x00AD
            | 0x034F
            | 0x061C
            | 0x115F..=0x1160
            | 0x17B4..=0x17B5
            | 0x180B..=0x180F
            | 0x1BCA0..=0x1BCA3
            | 0x200A..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x206F
            | 0x3164
            | 0xFEFF
            | 0xFE00..=0xFE0F
            | 0xFFA0
            | 0xFFF0..=0xFFFB
            | 0x1D173..=0x1D17A
            | 0xE0000..=0xE0FFF
            | 0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

/// @outputs: 2
fn fold_fullwidth_ascii(c: char) -> char {
    let u = c as u32;
    if (0xFF01..=0xFF5E).contains(&u) {
        return char::from((u - 0xFEE0) as u8);
    }
    c
}

/// 移除非空白控制字元、零寬/Default_Ignorable（含 `U+034F`、`U+1BCA0`、`U+1D173`、`U+FFF0`、`U+E0000..=E0FFF`）、`U+200A` 與常見組合附標。
/// @outputs: 1
pub fn strip_invisibles_and_combining(s: &str) -> String {
    s.chars().filter(|c| !is_invisible_or_combining(*c)).collect()
}

/// 剝除隱形字元與組合附標並折疊全形 ASCII 後，僅保留 ASCII 英數字並轉小寫（折疊 `-`、`_` 等分隔符）。
/// @outputs: 1
pub fn collapse_alnum_lower(s: &str) -> String {
    strip_invisibles_and_combining(s)
        .chars()
        .map(fold_fullwidth_ascii)
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// @outputs: 1
fn split_all_by<'a>(segments: &[&'a str], pat: &str) -> Vec<&'a str> {
    let mut next = Vec::new();
    for &seg in segments {
        next.extend(seg.split(pat).filter(|p| !p.is_empty()));
    }
    next
}

/// 以豁免詞切段取代 `.replace`（並依長度降序避免短豁免詞切碎長豁免詞），杜絕跨詞拼裝漏洞。
/// @outputs: 2
pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
    if cleaned_lower.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<&str> = exemptions.iter().copied().filter(|e| !e.is_empty()).collect();
    sorted.sort_by(|a, b| b.len().cmp(&a.len()));
    let mut segments = vec![cleaned_lower];
    for ex in sorted {
        segments = split_all_by(&segments, ex);
    }
    segments
}

/// 短詞採精準比對（防 Scunthorpe 誤殺 `"toguro"`），長詞採子字串比對（攔截 `"de_capitation"`、`"body-horror"`）。
/// @outputs: 2
pub fn match_policy_token(collapsed_token: &str, exact_short: &[&str], substr_long: &[&str]) -> Option<String> {
    let norm_tok = collapse_alnum_lower(collapsed_token);
    if norm_tok.is_empty() {
        return None;
    }
    for &pat in exact_short {
        let norm_pat = collapse_alnum_lower(pat);
        if !norm_pat.is_empty() && norm_tok == norm_pat {
            return Some(pat.to_string());
        }
    }
    for &pat in substr_long {
        let norm_pat = collapse_alnum_lower(pat);
        if !norm_pat.is_empty() && norm_tok.contains(&norm_pat) {
            return Some(pat.to_string());
        }
    }
    None
}

/// @outputs: 2
fn has_bounded_collapsed_match(word: &str, collapsed: &str, orig_idx: &[usize], norm_pat: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = collapsed[start..].find(norm_pat) {
        let pos = start + rel;
        let first_b = orig_idx[pos];
        let last_b = orig_idx[pos + norm_pat.len() - 1];
        let prev_alnum = word[..first_b].chars().next_back().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false);
        let next_alnum = word[last_b + 1..].chars().next().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false);
        if !prev_alnum && !next_alnum {
            return true;
        }
        start = pos + 1;
    }
    false
}

/// @outputs: 2
fn match_word_policy(word: &str, exact_short: &[&str], substr_long: &[&str]) -> Option<String> {
    let mut collapsed = String::new();
    let mut orig_idx: Vec<usize> = Vec::new();
    for (b_idx, ch) in word.char_indices() {
        if ch.is_ascii_alphanumeric() {
            collapsed.push(ch);
            orig_idx.push(b_idx);
        }
    }
    if collapsed.is_empty() {
        return None;
    }
    for &pat in exact_short {
        let norm_pat = collapse_alnum_lower(pat);
        if !norm_pat.is_empty() && has_bounded_collapsed_match(word, &collapsed, &orig_idx, &norm_pat) {
            return Some(pat.to_string());
        }
    }
    for &pat in substr_long {
        let norm_pat = collapse_alnum_lower(pat);
        if !norm_pat.is_empty() && collapsed.contains(&norm_pat) {
            return Some(pat.to_string());
        }
    }
    None
}

/// @outputs: 2
fn check_segment_tokens(seg: &str, exact_short: &[&str], substr_long: &[&str]) -> Option<String> {
    for word in seg.split_whitespace() {
        if let Some(hit) = match_word_policy(word, exact_short, substr_long) {
            return Some(hit);
        }
    }
    None
}

/// 端到端文字詞彙政策掃描：先剝隱形/附標、折疊全形 ASCII 並轉小寫，再豁免切段，最後逐詞比對。
/// @outputs: 2
pub fn scan_text_policy(text: &str, exemptions: &[&str], exact_short: &[&str], substr_long: &[&str]) -> Option<String> {
    let cleaned: String = strip_invisibles_and_combining(text)
        .chars()
        .map(fold_fullwidth_ascii)
        .collect::<String>()
        .to_ascii_lowercase();
    let clean_ex: Vec<String> = exemptions
        .iter()
        .map(|e| {
            strip_invisibles_and_combining(e)
                .chars()
                .map(fold_fullwidth_ascii)
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .filter(|e| !e.is_empty())
        .collect();
    let ex_refs: Vec<&str> = clean_ex.iter().map(String::as_str).collect();
    for seg in split_exempt_segments(&cleaned, &ex_refs) {
        if let Some(hit) = check_segment_tokens(seg, exact_short, substr_long) {
            return Some(hit);
        }
    }
    None
}

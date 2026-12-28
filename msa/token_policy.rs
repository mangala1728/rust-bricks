// ## Map
// Role: msa/token_policy — Unicode 反繞過與防 Scunthorpe 詞彙政策微積木之量測系統分析（MSA）零件。
// Inputs: 原始文字、豁免詞清單、短詞精準名單、長詞子字串名單。
// Outputs: 參考實作結果、已知瑕疵挑戰件結果、20,000 筆隨機混淆詞元盲測。
// Invariants: 獨立於 src/token_policy.rs（不得 use rust_bricks::token_policy）；先過公開標準件才可量產品。
//
// @msa-standard-source: Unicode Combining Marks / Default Ignorable stripping & Anti-Scunthorpe Token Policy Specification
// @msa-blind: match_policy_token
// @msa-escape: multi-station
// @msa-station-cost: high

pub mod standard {
    fn is_ignorable(c: char) -> bool {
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

    fn fold_fullwidth_ascii(c: char) -> char {
        let u = c as u32;
        if (0xFF01..=0xFF5E).contains(&u) {
            return char::from((u - 0xFEE0) as u8);
        }
        c
    }

    pub fn strip_invisibles_and_combining(s: &str) -> String {
        s.chars().filter(|c| !is_ignorable(*c)).collect()
    }

    pub fn collapse_alnum_lower(s: &str) -> String {
        strip_invisibles_and_combining(s)
            .chars()
            .map(fold_fullwidth_ascii)
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    }

    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        if cleaned_lower.is_empty() {
            return Vec::new();
        }
        let mut sorted: Vec<&str> = exemptions.iter().copied().filter(|e| !e.is_empty()).collect();
        sorted.sort_by(|a, b| b.len().cmp(&a.len()));
        let mut segments = vec![cleaned_lower];
        for ex in sorted {
            let mut next = Vec::new();
            for &seg in &segments {
                next.extend(seg.split(ex).filter(|p| !p.is_empty()));
            }
            segments = next;
        }
        segments
    }

    pub fn match_policy_token(
        collapsed_token: &str,
        exact_short: &[&str],
        substr_long: &[&str],
    ) -> Option<String> {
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

    fn bounded_exact_match(word: &str, collapsed: &str, orig_idx: &[usize], norm_pat: &str) -> bool {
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

    pub fn scan_text_policy(
        text: &str,
        exemptions: &[&str],
        exact_short: &[&str],
        substr_long: &[&str],
    ) -> Option<String> {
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
            for word in seg.split_whitespace() {
                let mut collapsed = String::new();
                let mut orig_idx = Vec::new();
                for (b_idx, ch) in word.char_indices() {
                    if ch.is_ascii_alphanumeric() {
                        collapsed.push(ch);
                        orig_idx.push(b_idx);
                    }
                }
                for &pat in exact_short {
                    let norm_pat = collapse_alnum_lower(pat);
                    if !norm_pat.is_empty() && bounded_exact_match(word, &collapsed, &orig_idx, &norm_pat) {
                        return Some(pat.to_string());
                    }
                }
                for &pat in substr_long {
                    let norm_pat = collapse_alnum_lower(pat);
                    if !norm_pat.is_empty() && collapsed.contains(&norm_pat) {
                        return Some(pat.to_string());
                    }
                }
            }
        }
        None
    }
}

/// 挑戰件 1：短詞誤用 `.contains()` 造成 Scunthorpe 誤殺（`"toguro"` 命中 `"guro"`）
pub mod challenge_scunthorpe_substring_short {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(
        collapsed_token: &str,
        exact_short: &[&str],
        substr_long: &[&str],
    ) -> Option<String> {
        let norm_tok = collapse_alnum_lower(collapsed_token);
        for &pat in exact_short {
            let norm_pat = collapse_alnum_lower(pat);
            if !norm_pat.is_empty() && norm_tok.contains(&norm_pat) {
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
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 2：僅移除 `U+200B..=200F`，漏掉 `U+034F` 與組合附標區段
pub mod challenge_missing_combining_strip {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        s.chars()
            .filter(|c| !matches!(*c as u32, 0x200B..=0x200F))
            .collect()
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 3：豁免詞使用 `.replace("", ...)` 造成 `"golow_gorere"` 跨詞拼出 `"gore"`
pub mod challenge_replace_splice_exempt {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        let mut cur = strip_invisibles_and_combining(t).to_ascii_lowercase();
        for &ex in e {
            cur = cur.replace(ex, "");
        }
        match_policy_token(&cur, s, l)
    }
}

/// 挑戰件 4：未跳過空字串規則 `""`（造成誤殺所有輸入）
pub mod challenge_empty_pattern_bypass {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        let norm_tok = collapse_alnum_lower(tok);
        for &pat in s {
            if norm_tok == pat {
                return Some(pat.to_string());
            }
        }
        for &pat in l {
            if norm_tok.contains(pat) {
                return Some(pat.to_string());
            }
        }
        None
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 5：`match_policy_token` 未折疊分隔符（漏抓 `"g-u-r-o"` 與 `"de_capitation"`）
pub mod challenge_missing_separator_collapse {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        let norm_tok = tok.to_ascii_lowercase();
        for &pat in s {
            if !pat.is_empty() && norm_tok == pat {
                return Some(pat.to_string());
            }
        }
        for &pat in l {
            if !pat.is_empty() && norm_tok.contains(pat) {
                return Some(pat.to_string());
            }
        }
        None
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 6（紅隊彈殼 Shot 6）：`tag:g-u-r-o` 遭切段後誤判為安全
pub mod challenge_delimiter_prefix_bypass {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        let cleaned = strip_invisibles_and_combining(t).to_ascii_lowercase();
        for seg in split_exempt_segments(&cleaned, e) {
            for word in seg.split(|c: char| !c.is_ascii_alphanumeric()) {
                if let Some(hit) = match_policy_token(word, s, l) {
                    return Some(hit);
                }
            }
            for word in seg.split_whitespace() {
                if let Some(hit) = match_policy_token(word, s, l) {
                    return Some(hit);
                }
            }
        }
        None
    }
}

/// 挑戰件 7（紅隊彈殼 Shot 8）：豁免詞未按長度降序，短詞提前切碎長詞（`"very_low_gore_clip"`）
pub mod challenge_unsorted_exemptions {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        let mut segments = vec![cleaned_lower];
        for &ex in exemptions {
            if ex.is_empty() {
                continue;
            }
            let mut next = Vec::new();
            for &seg in &segments {
                next.extend(seg.split(ex).filter(|p| !p.is_empty()));
            }
            segments = next;
        }
        segments
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 8（紅隊彈殼 Shot 9）：漏剝 Unicode Tags (`U+E0020`) 與變體選擇子擴充 (`U+E0100`)
pub mod challenge_missing_unicode_tags_strip {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        s.chars()
            .filter(|c| !matches!(*c as u32, 0x00AD | 0x034F | 0x200B..=0x200F | 0x2060 | 0xFEFF | 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F | 0xFE00..=0xFE0F))
            .collect()
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 9（Round 2 Shot 6）：漏剝 `U+1BCA0` / `U+E0002` / `U+1D173` / `U+FFF0`
pub mod challenge_missing_extended_ignorable {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        s.chars()
            .filter(|c| !matches!(*c as u32, 0x00AD | 0x034F | 0x200B..=0x200F | 0x2060 | 0xFEFF | 0x0300..=0x036F | 0xE0020..=0xE007F))
            .collect()
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::scan_text_policy(t, e, s, l)
    }
}

/// 挑戰件 10（Round 2 Shot 7a）：未剝除極窄 Hair Space `U+200A`（真正自 `is_ignorable` 省略 `0x200A`）
pub mod challenge_missing_hair_space_strip {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        s.chars()
            .filter(|c| {
                let u = *c as u32;
                !matches!(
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
                        | 0x200B..=0x200F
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
            })
            .collect()
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        super::standard::collapse_alnum_lower(s)
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        let cleaned = strip_invisibles_and_combining(t).to_ascii_lowercase();
        let ex_refs: Vec<&str> = e.iter().copied().filter(|x| !x.is_empty()).collect();
        for seg in split_exempt_segments(&cleaned, &ex_refs) {
            for word in seg.split_whitespace() {
                if let Some(hit) = match_policy_token(word, s, l) {
                    return Some(hit);
                }
            }
        }
        None
    }
}

/// 挑戰件 11（Round 2 Shot 8）：未折疊全形 ASCII（`ｇｕｒｏ`、`ｄｅ＿ｃａｐｉｔａｔｉｏｎ` 繞過）
pub mod challenge_missing_fullwidth_fold {
    pub fn strip_invisibles_and_combining(s: &str) -> String {
        super::standard::strip_invisibles_and_combining(s)
    }
    pub fn collapse_alnum_lower(s: &str) -> String {
        strip_invisibles_and_combining(s)
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    }
    pub fn split_exempt_segments<'a>(cleaned_lower: &'a str, exemptions: &[&str]) -> Vec<&'a str> {
        super::standard::split_exempt_segments(cleaned_lower, exemptions)
    }
    pub fn match_policy_token(tok: &str, s: &[&str], l: &[&str]) -> Option<String> {
        super::standard::match_policy_token(tok, s, l)
    }
    pub fn scan_text_policy(t: &str, e: &[&str], s: &[&str], l: &[&str]) -> Option<String> {
        let cleaned = strip_invisibles_and_combining(t).to_ascii_lowercase();
        let ex_refs: Vec<&str> = e.iter().copied().filter(|x| !x.is_empty()).collect();
        for seg in split_exempt_segments(&cleaned, &ex_refs) {
            for word in seg.split_whitespace() {
                if let Some(hit) = match_policy_token(word, s, l) {
                    return Some(hit);
                }
            }
        }
        None
    }
}

pub fn standard_parts_ok() -> bool {
    standard::strip_invisibles_and_combining("g\u{0301}ore") == "gore"
        && standard::strip_invisibles_and_combining("de\u{034f}capitation") == "decapitation"
        && standard::split_exempt_segments("golow_gorere", &["low_gore"]) == vec!["go", "re"]
        && standard::match_policy_token("toguro", &["guro", "gore"], &["decapitation"]).is_none()
        && standard::match_policy_token("g-u-r-o", &["guro"], &[]) == Some("guro".to_string())
        && standard::match_policy_token("de_capitation", &[], &["decapitation"])
            == Some("decapitation".to_string())
}

pub fn blind_check(
    candidate: fn(&str, &[&str], &[&str]) -> Option<String>,
    n: usize,
) -> (usize, usize) {
    const TOKENS: [&str; 16] = [
        "toguro", "guro", "gore", "rodeo", "decapitation", "dismemberment",
        "bodyhorror", "gorgeous", "category", "go_re", "ｇｕｒｏ", "ｔｏｇｕｒｏ",
        "ｄｅ＿ｃａｐｉｔａｔｉｏｎ", "RODEO", "ACTION", "",
    ];
    const SHORT_LIST: [&str; 4] = ["guro", "gore", "rodeo", ""];
    const LONG_LIST: [&str; 4] = ["decapitation", "dismemberment", "body_horror", ""];
    const INJECT: [&str; 11] = [
        "", "\u{0301}", "\u{034f}", "\u{200a}", "\u{200b}", "\u{1bca0}",
        "\u{e0020}", "\u{1d173}", "\u{fff0}", "-", "_",
    ];
    let mut state: u64 = 0x243F_6A88_85A3_08D3;
    let mut mismatches = 0usize;
    for i in 0..n {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let base = TOKENS[(state as usize) % TOKENS.len()];
        let inj_a = INJECT[((state >> 8) as usize) % INJECT.len()];
        let inj_b = INJECT[((state >> 16) as usize) % INJECT.len()];
        let tok = if base.is_empty() {
            String::new()
        } else {
            let chars: Vec<char> = base.chars().collect();
            let split_at = (i + (state as usize >> 24)) % chars.len().max(1);
            let head: String = chars[..split_at].iter().collect();
            let tail: String = chars[split_at..].iter().collect();
            let extra = if (state & 1) == 0 { "" } else { if (i % 2) == 0 { "x" } else { "0" } };
            format!("{inj_a}{head}{inj_b}{tail}{extra}")
        };
        if candidate(&tok, &SHORT_LIST, &LONG_LIST)
            != standard::match_policy_token(&tok, &SHORT_LIST, &LONG_LIST)
        {
            mismatches += 1;
        }
    }
    (mismatches, n)
}

// ## Map
// Role: media/subtitle_vtt_export — YouTube 獨立上傳用 UTF-8 無 BOM 剝除與 SRT→WebVTT 轉換純函式積木。
// Inputs: SRT 純文字內容、BCP-47 語言代碼（如 zh-TW / zh-CN）。
// Outputs: 無 BOM 之標準 WebVTT 字串與正規化 SRT 字串。
// Invariants: 零外部依賴、零全域可變狀態、禁止 unsafe、無遞迴、函式 <= 100 行、巢狀 <= 2。

#![forbid(unsafe_code)]

use crate::subtitle_qa_audit::{format_srt_timestamp_ms, parse_srt_timestamp_ms};

/// 剝除 UTF-8 BOM 並正規化換行符號為 LF（純空白列視為空行以防止跨塊吞併）
/// @outputs: 1
pub fn normalize_utf8_no_bom(text: &str) -> String {
    let stripped = text.trim_start_matches('\u{FEFF}');
    let normalized = stripped.replace("\r\n", "\n").replace('\r', "\n");
    let cleaned_lines: Vec<&str> = normalized
        .lines()
        .map(|l| if l.trim().is_empty() { "" } else { l })
        .collect();
    let joined = cleaned_lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    format!("{trimmed}\n")
}

/// 將單一時間軸列（00:00:01,000 --> 00:00:03,000）轉換為 WebVTT 毫秒點格式
/// @outputs: 2
fn convert_timing_line_to_vtt(line: &str) -> Option<String> {
    let arrow_pos = line.find("-->")?;
    let start_ms = parse_srt_timestamp_ms(&line[..arrow_pos])?;
    let end_ms = parse_srt_timestamp_ms(&line[arrow_pos + 3..])?;
    let s_vtt = format_srt_timestamp_ms(start_ms).replace(',', ".");
    let e_vtt = format_srt_timestamp_ms(end_ms).replace(',', ".");
    Some(format!("{s_vtt} --> {e_vtt}"))
}

/// 將 SRT 純文字轉換為標準 YouTube WebVTT (.vtt) 格式（UTF-8 無 BOM，BCP-47 標頭防注入）
/// @outputs: 1
pub fn convert_srt_to_webvtt(srt_text: &str, lang_code: &str) -> String {
    let first_line = lang_code.split(&['\r', '\n'][..]).next().unwrap_or("");
    let safe_lang: String = first_line
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let lang = if safe_lang.is_empty() { "zh-TW" } else { safe_lang.as_str() };
    let clean = normalize_utf8_no_bom(srt_text);
    let mut out = format!("WEBVTT\nKind: captions\nLanguage: {lang}\n");
    if clean.is_empty() {
        return out;
    }

    for block in clean.split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() < 3 {
            continue;
        }
        let Some(vtt_time) = convert_timing_line_to_vtt(lines[1]) else {
            continue;
        };
        let body = lines[2..].join("\n");
        out.push_str(&format!("\n{}\n{vtt_time}\n{body}\n", lines[0]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_strip_bom_and_convert_to_webvtt() {
        let srt = "\u{FEFF}1\r\n00:00:01,250 --> 00:00:03,500\r\nKrishna 與 Radha\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,125\r\n第二句\r\n";
        let norm = normalize_utf8_no_bom(srt);
        assert!(!norm.starts_with('\u{FEFF}'));
        assert!(!norm.contains('\r'));

        let vtt = convert_srt_to_webvtt(srt, "zh-TW");
        assert!(vtt.starts_with("WEBVTT\nKind: captions\nLanguage: zh-TW\n"));
        assert!(vtt.contains("00:00:01.250 --> 00:00:03.500\nKrishna 與 Radha\n"));
        assert!(vtt.contains("00:00:04.000 --> 00:00:06.125\n第二句\n"));
    }

    /// @outputs: 1
    #[test]
    fn test_empty_srt_produces_valid_vtt_header() {
        let vtt = convert_srt_to_webvtt("\u{FEFF}   \r\n", "");
        assert_eq!(vtt, "WEBVTT\nKind: captions\nLanguage: zh-TW\n");
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_attack3_whitespace_blank_line_and_lang_sanitization() {
        let srt = "1\n00:00:01,000 --> 00:00:02,000\n第一句\n   \n2\n00:00:03,000 --> 00:00:04,000\n第二句\n";
        let vtt = convert_srt_to_webvtt(srt, "zh-TW\n\n00:00:00.000 --> 00:00:05.000\nINJECT");
        assert!(vtt.contains("00:00:01.000 --> 00:00:02.000\n第一句\n"));
        assert!(vtt.contains("00:00:03.000 --> 00:00:04.000\n第二句\n"));
        assert!(!vtt.contains("INJECT"));
    }
}

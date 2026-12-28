// SPDX-License-Identifier: MIT
// ## Map
// - Role: core/terminal_sanitize — 終端／Markdown／JSON 安全消毒狀態機、Bidi 防護與嚴格有界 UTF-8 解碼純演算法積木
// - Inputs: 任意字串切片 &str、有界讀取位元組 &[u8] 與截斷旗標 bool
// - Outputs: 淨化字串 String、正規化鍵值 String、字元安全布林、嚴格解碼 Result<&str, &'static str>
// - Invariants: 零外部依賴、零檔案 I/O、零全域可變狀態、零遞迴、巢狀深度 <= 2、單函式 <= 60 行、資料層消毒與顯示層 Markdown 跳脫徹底解耦、零 unwrap/expect/panic/unsafe
// - Known Non-Goals:
//   - `sanitize_md_cell` 針對純文字 Markdown 表格防破版，不轉義 `<`/`>`/`&` HTML 標籤（送入 raw-HTML 渲染器須另行 HTML escaping）。
//   - `json_escape` 依 RFC 8259 並轉義 `U+2028`/`U+2029`；嵌入 HTML `<script>` 標籤時呼叫端須另轉義 `</script>`。
//   - `decode_strict_utf8` 假設有界讀取緩衝長度 `>= 4` bytes（`< 4` 且全為未完尾碼時回傳 `Ok("")`）。
//   - 2/3-byte ISO-2022 字集切換序列（如 `ESC(B`）不納入 4 狀態機。

/// Escape-sequence parser state for ECMA-48 CSI/OSC/DCS/PM/APC/SOS stripping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AnsiState {
    Normal,
    Esc,
    Csi,
    Osc,
}

/// Returns `true` for invisible Unicode format/bidi characters (single source of truth).
/// Covers soft hyphen, Arabic Letter Mark (`U+061C`), ZWSP..RLM, bidi overrides, word joiner/isolates, BOM, and Unicode Tags.
/// @outputs: 2
fn is_invisible_format_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00ad}'
            | '\u{061c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

/// Removes invisible Unicode format and bidi control characters.
/// @outputs: 1
pub fn strip_invisible_format_chars(s: &str) -> String {
    s.chars().filter(|&c| !is_invisible_format_char(c)).collect()
}

/// Normalizes a display name for case-insensitive, format-char-immune duplicate detection.
/// @outputs: 1
pub fn normalize_display_key(name: &str) -> String {
    strip_invisible_format_chars(name).trim().to_lowercase()
}

/// Returns `true` for control chars, line/paragraph separators, and invisible/bidi format chars.
/// @outputs: 2
pub fn is_unsafe_display_char(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}') || is_invisible_format_char(ch)
}

/// Strips ECMA-48 CSI/OSC/DCS/PM/APC/SOS sequences (7-bit & 8-bit C1) and unsafe controls WITHOUT Markdown escaping.
/// @outputs: 1
pub fn sanitize_reason_token(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut state = AnsiState::Normal;
    for ch in s.chars() {
        state = step_sanitize_char(state, ch, false, &mut out);
    }
    out
}

/// Strips ECMA-48 escape sequences, unsafe display/bidi chars, and escapes `\`, `|`, and `` ` `` for safe Markdown cells.
/// @outputs: 1
pub fn sanitize_md_cell(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut state = AnsiState::Normal;
    for ch in s.chars() {
        state = step_sanitize_char(state, ch, true, &mut out);
    }
    out
}

/// Maps an escape-introducer byte (7-bit `ESC` or 8-bit C1 control) to its next parser state, if any.
/// @outputs: 2
fn c1_or_esc_state(ch: char) -> Option<AnsiState> {
    match ch {
        '\x1b' => Some(AnsiState::Esc),
        '\u{009b}' => Some(AnsiState::Csi),
        '\u{009d}' | '\u{0090}' | '\u{0098}' | '\u{009e}' | '\u{009f}' => Some(AnsiState::Osc),
        _ => None,
    }
}

/// Advances the ANSI/display sanitizer state machine by one character.
/// @outputs: 4
fn step_sanitize_char(state: AnsiState, ch: char, escape_md: bool, out: &mut String) -> AnsiState {
    match state {
        AnsiState::Esc => {
            if let Some(next) = c1_or_esc_state(ch) {
                return next;
            }
            match ch {
                '[' => AnsiState::Csi,
                ']' | 'P' | '_' | '^' | 'X' => AnsiState::Osc,
                _ => AnsiState::Normal,
            }
        }
        AnsiState::Csi => step_csi_char(ch),
        AnsiState::Osc => step_osc_char(ch),
        AnsiState::Normal if escape_md => emit_normal_md_char(ch, out),
        AnsiState::Normal => emit_normal_reason_char(ch, out),
    }
}

/// Advances `AnsiState::Csi`, allowing ECMA-48 abort/restart on `ESC` or C1 introducers.
/// @outputs: 4
fn step_csi_char(ch: char) -> AnsiState {
    if let Some(next) = c1_or_esc_state(ch) {
        return next;
    }
    if matches!(ch, '\x40'..='\x7e') { AnsiState::Normal } else { AnsiState::Csi }
}

/// Advances `AnsiState::Osc` (and DCS/SOS/PM/APC), terminating on `BEL` (`\x07`), C1 `ST` (`\u{009c}`), or `ESC`.
/// @outputs: 4
fn step_osc_char(ch: char) -> AnsiState {
    match ch {
        '\x07' | '\u{009c}' => AnsiState::Normal,
        '\x1b' => AnsiState::Esc,
        _ => AnsiState::Osc,
    }
}

/// Emits one non-escape character into a data-layer reason token (no Markdown escaping).
/// @outputs: 2
fn emit_normal_reason_char(ch: char, out: &mut String) -> AnsiState {
    if let Some(next) = c1_or_esc_state(ch) {
        return next;
    }
    if is_unsafe_display_char(ch) {
        out.push(' ');
    } else {
        out.push(ch);
    }
    AnsiState::Normal
}

/// Emits one non-escape character into a sanitized Markdown table cell.
/// @outputs: 2
fn emit_normal_md_char(ch: char, out: &mut String) -> AnsiState {
    if let Some(next) = c1_or_esc_state(ch) {
        return next;
    }
    match ch {
        '\\' => out.push_str("\\\\"),
        '|' => out.push_str("\\|"),
        '`' => out.push('\''),
        c if is_unsafe_display_char(c) => out.push(' '),
        c => out.push(c),
    }
    AnsiState::Normal
}

/// Escapes a string safely for JSON output (including U+2028 and U+2029 line/paragraph separators).
/// @outputs: 1
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Validates UTF-8 strictly; only trims an incomplete trailing code point when `was_truncated` is `true`.
/// @outputs: 2
pub fn decode_strict_utf8(raw_bytes: &[u8], was_truncated: bool) -> Result<&str, &'static str> {
    match std::str::from_utf8(raw_bytes) {
        Ok(s) => Ok(s),
        Err(e) if was_truncated && e.error_len().is_none() => {
            std::str::from_utf8(&raw_bytes[..e.valid_up_to()]).map_err(|_| "invalid UTF-8 encoding")
        }
        Err(_) => Err("invalid UTF-8 encoding"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_invisible_and_display_key_normalization() {
        assert_eq!(strip_invisible_format_chars("de\u{200b}\u{00ad}\u{061c}\u{202e}\u{2060}\u{feff}\u{e0061}ploy"), "deploy");
        assert_eq!(normalize_display_key("\u{200b}   \u{200b}"), "");
        assert_eq!(normalize_display_key("admin\u{061c}\u{e0061}"), "admin");
        assert_eq!(normalize_display_key("Über"), "über");
        assert_eq!(normalize_display_key("  Deploy\u{200b} "), "deploy");
    }

    /// @outputs: 1
    #[test]
    fn test_decoupled_reason_and_md_sanitization() {
        assert_eq!(sanitize_reason_token("a|b`c\\d"), "a|b`c\\d");
        assert_eq!(sanitize_md_cell("a|b`c\\d"), "a\\|b'c\\\\d");
        assert_eq!(sanitize_md_cell("x\x1b[2@y"), "xy");
        assert_eq!(sanitize_md_cell("a\x1b]0;title\x07b"), "ab");
        assert_eq!(sanitize_reason_token("evil\x1b]0;pwn"), "evil");
        assert_eq!(sanitize_md_cell("safe\u{202e}\u{2066}\u{2028}\u{2029}end"), "safe    end");
        assert_eq!(sanitize_reason_token("safe\u{202e}\u{2066}\u{2028}\u{2029}end"), "safe    end");
        assert_eq!(sanitize_md_cell("ad\u{2060}min\u{00ad}1"), "ad min 1");
        assert!(is_unsafe_display_char('\u{061c}'));
        assert!(is_unsafe_display_char('\u{e0061}'));
        assert!(is_unsafe_display_char('\u{00ad}'));
        assert!(is_unsafe_display_char('\u{2060}'));
        assert!(is_unsafe_display_char('\u{202e}'));
        assert!(is_unsafe_display_char('\u{2028}'));
        assert!(is_unsafe_display_char('\x07'));
        assert!(!is_unsafe_display_char('A'));
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_ecma48_c1_and_abort_sequences() {
        assert_eq!(sanitize_reason_token("\u{009b}31mPWN\u{009b}0m"), "PWN");
        assert_eq!(sanitize_md_cell("\u{009d}0;title\u{009c}ok"), "ok");
        assert_eq!(sanitize_md_cell("\x1b]0;title\u{009c}critical_data"), "critical_data");
        assert_eq!(sanitize_reason_token("\x1b[31\x1b]0;secret\x07ok"), "ok");
        assert_eq!(sanitize_reason_token("\x1b\x1b[31mred"), "red");
        assert_eq!(sanitize_reason_token("\x1bP1$q\x1b\\ok"), "ok");
        assert_eq!(sanitize_reason_token("\x1b_apc\x1b\\ok"), "ok");
        assert_eq!(sanitize_reason_token("\u{0090}dcs\u{009c}ok"), "ok");
        assert_eq!(sanitize_reason_token("\x1b^pm\x1b\\ok"), "ok");
        assert_eq!(sanitize_reason_token("\x1bXsos\x1b\\ok"), "ok");
        assert_eq!(sanitize_reason_token("\u{009f}apc\u{009c}ok"), "ok");
        assert_eq!(sanitize_reason_token("\x1b\u{009b}31mred"), "red");
    }

    /// @outputs: 1
    #[test]
    fn test_json_escape_golden_vectors() {
        assert_eq!(
            json_escape("a\"b\\c\nd\re\tf\u{2028}g\u{2029}h\x07i"),
            "a\\\"b\\\\c\\nd\\re\\tf\\u2028g\\u2029h i"
        );
        assert_eq!(json_escape(""), "");
    }

    /// @outputs: 1
    #[test]
    fn test_decode_strict_utf8_boundaries() {
        assert_eq!(decode_strict_utf8(b"", false), Ok(""));
        assert_eq!(decode_strict_utf8("繁體中文".as_bytes(), false), Ok("繁體中文"));
        assert_eq!(decode_strict_utf8(b"ok\xe4\xb8", true), Ok("ok"));
        assert_eq!(decode_strict_utf8(b"ok\xe4\xb8", false), Err("invalid UTF-8 encoding"));
        assert_eq!(decode_strict_utf8(b"abc\xffaa", true), Err("invalid UTF-8 encoding"));
        assert_eq!(decode_strict_utf8(b"\xff\xfe", false), Err("invalid UTF-8 encoding"));
    }
}

// SPDX-License-Identifier: LicenseRef-Project-License
//! ## Map
//! - Role: pure-algorithm JS DOM XSS scanner brick (`strip_js_comments_and_quotes`, `find_dom_xss_sinks`)
//! - Inputs: JavaScript source text (`&str`)
//! - Outputs: Comment/quote/regex/template-stripped JS (`String`) and 1-based `(line, token)` DOM XSS sink hits
//! - Invariants: Zero external dependencies; zero unsafe; zero recursion (`R09-7`); bounded linear loops (`R09-8`); nesting `<= 2`.

const MAX_JS_BYTES: usize = 5 * 1024 * 1024;
const MAX_HITS: usize = 200;

/// Checks if a byte immediately before `/` permits a JS regex literal rather than division.
/// @outputs: 2
fn is_prev_regex_char(b: u8) -> bool {
    matches!(b, b'=' | b'(' | b'[' | b',' | b':' | b';' | b'!' | b'&' | b'|' | b'?' | b'{' | b'}' | b'~' | b'*' | b'%' | b'^' | b'<' | b'>')
}

/// Checks if a trailing identifier before `/` is a JS keyword permitting a regex literal.
/// @outputs: 2
fn is_regex_prev_keyword(word: &[u8]) -> bool {
    matches!(
        word,
        b"return" | b"throw" | b"case" | b"in" | b"of" | b"typeof" | b"void"
            | b"delete" | b"new" | b"yield" | b"await" | b"else" | b"do" | b"default"
    )
}

/// Returns `true` when `)` at `close_idx` closes an `if`/`while`/`for`/`with` condition (so `/` starts regex).
/// @outputs: 2
fn is_control_paren_close(bytes: &[u8], close_idx: usize) -> bool {
    let mut depth = 1usize;
    let mut p = close_idx;
    let mut steps = 0usize;
    while p > 0 && depth > 0 && steps < 4096 {
        p -= 1;
        steps += 1;
        if bytes[p] == b')' { depth += 1; }
        else if bytes[p] == b'(' { depth -= 1; }
    }
    if depth != 0 { return false; }
    while p > 0 && bytes[p - 1].is_ascii_whitespace() { p -= 1; }
    let end = p;
    while p > 0 && (bytes[p - 1].is_ascii_alphanumeric() || bytes[p - 1] == b'_') { p -= 1; }
    matches!(&bytes[p..end], b"if" | b"while" | b"for" | b"with")
}

/// Determines whether `/` at byte index `idx` starts a JS regex literal or a division operator.
/// @outputs: 2
/// @domain: idx [0..5242880]
pub fn is_js_regex_start(bytes: &[u8], idx: usize) -> bool {
    if idx > MAX_JS_BYTES || idx >= bytes.len() { return false; }
    let mut k = idx;
    while k > 0 && bytes[k - 1].is_ascii_whitespace() { k -= 1; }
    if k == 0 { return true; }
    let prev = bytes[k - 1];
    if prev == b')' { return is_control_paren_close(bytes, k - 1); }
    if prev == b'+' || prev == b'-' { return !(k >= 2 && bytes[k - 2] == prev); }
    if is_prev_regex_char(prev) { return true; }
    let end = k;
    while k > 0 && (bytes[k - 1].is_ascii_alphanumeric() || bytes[k - 1] == b'_' || bytes[k - 1] == b'$') { k -= 1; }
    let mut pre = k;
    while pre > 0 && bytes[pre - 1].is_ascii_whitespace() { pre -= 1; }
    if pre > 0 && bytes[pre - 1] == b'.' { return false; }
    is_regex_prev_keyword(&bytes[k..end])
}

/// Handles one byte inside a JS regex literal body; returns `(closed, next_idx)`.
/// @outputs: 2
fn step_regex_byte(b: u8, in_class: &mut bool, start: usize, j: usize, n: usize, out: &mut [u8]) -> (bool, usize) {
    if b == b'\\' { return (false, (j + 2).min(n)); }
    if b == b'[' { *in_class = true; return (false, j + 1); }
    if b == b']' { *in_class = false; return (false, j + 1); }
    if b == b'/' && !*in_class { blank_keep_nl(out, start + 1, j); return (true, j + 1); }
    (false, j + 1)
}

/// Skips trailing ASCII regex flag characters starting at `j`.
/// @outputs: 1
fn skip_regex_flags(bytes: &[u8], mut j: usize) -> usize {
    while j < bytes.len() && bytes[j].is_ascii_alphabetic() { j += 1; }
    j
}

/// Consumes a JS regex literal starting at `start`, blanking its body to spaces while preserving `\n`.
/// @outputs: 1
/// @domain: start [0..5242880]
fn consume_js_regex(bytes: &[u8], out: &mut [u8], start: usize) -> usize {
    let n = bytes.len();
    if start > MAX_JS_BYTES || start >= n { return n; }
    let mut j = start + 1;
    let mut in_class = false;
    while j < n && bytes[j] != b'\n' {
        let (closed, next_j) = step_regex_byte(bytes[j], &mut in_class, start, j, n, out);
        j = next_j;
        if closed { return skip_regex_flags(bytes, j); }
    }
    start + 1
}

/// Replaces bytes `[start..end]` with ASCII space except `\n`.
/// @outputs: 0
fn blank_keep_nl(buf: &mut [u8], start: usize, end: usize) {
    let limit = end.min(buf.len());
    let mut k = start;
    while k < limit {
        if buf[k] != b'\n' {
            buf[k] = b' ';
        }
        k += 1;
    }
}

/// Advances one step while inside a template literal text segment.
/// @outputs: 2
fn step_in_template(bytes: &[u8], out: &mut [u8], i: usize, tpl_braces: &mut Vec<usize>, in_tpl: &mut bool) -> usize {
    let n = bytes.len();
    let b = bytes[i];
    if b == b'\\' {
        blank_keep_nl(out, i, (i + 2).min(n));
        return (i + 2).min(n);
    }
    if b == b'`' {
        *in_tpl = false;
        return i + 1;
    }
    if b == b'$' && i + 1 < n && bytes[i + 1] == b'{' {
        blank_keep_nl(out, i, i + 2);
        tpl_braces.push(1);
        *in_tpl = false;
        return i + 2;
    }
    if out[i] != b'\n' {
        out[i] = b' ';
    }
    i + 1
}

/// Advances past a `//` line comment, `/* */` block comment, or `'...'`/`"..."` string literal if present.
/// @outputs: 2
fn step_comment_or_quote(bytes: &[u8], out: &mut [u8], i: usize) -> Option<usize> {
    let n = bytes.len();
    let b = bytes[i];
    let nxt = if i + 1 < n { bytes[i + 1] } else { 0 };
    if b == b'/' && nxt == b'/' {
        let mut j = i;
        while j < n && bytes[j] != b'\n' { j += 1; }
        blank_keep_nl(out, i, j);
        return Some(j);
    }
    if b == b'/' && nxt == b'*' {
        let mut j = i + 2;
        while j + 1 < n && !(bytes[j] == b'*' && bytes[j + 1] == b'/') { j += 1; }
        let end = if j + 1 < n { j + 2 } else { n };
        blank_keep_nl(out, i, end);
        return Some(end);
    }
    if b == b'\'' || b == b'"' {
        let mut j = i + 1;
        while j < n && bytes[j] != b {
            j += if bytes[j] == b'\\' { 2 } else { 1 };
        }
        blank_keep_nl(out, i + 1, j.min(n));
        return Some((j + 1).min(n));
    }
    None
}

/// Updates template-expression brace depth stack for `{` and `}`.
/// @outputs: 0
fn update_tpl_braces(b: u8, tpl_braces: &mut Vec<usize>, in_tpl: &mut bool) {
    if tpl_braces.is_empty() { return; }
    if b == b'{' {
        if let Some(top) = tpl_braces.last_mut() { *top += 1; }
        return;
    }
    if b == b'}' {
        if let Some(top) = tpl_braces.last_mut() { *top = top.saturating_sub(1); }
        if tpl_braces.last() == Some(&0) { tpl_braces.pop(); *in_tpl = true; }
    }
}

/// Strips JS comments, quotes, regex literals, and template text while preserving `${...}` code and newlines.
/// @outputs: 1
pub fn strip_js_comments_and_quotes(js: &str) -> String {
    let bytes = js.as_bytes();
    if bytes.len() > MAX_JS_BYTES { return String::new(); }
    let mut out = bytes.to_vec();
    let mut tpl_braces: Vec<usize> = Vec::new();
    let mut in_tpl = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if in_tpl { i = step_in_template(bytes, &mut out, i, &mut tpl_braces, &mut in_tpl); continue; }
        if let Some(next_i) = step_comment_or_quote(bytes, &mut out, i) { i = next_i; continue; }
        let b = bytes[i];
        if b == b'/' && is_js_regex_start(bytes, i) { i = consume_js_regex(bytes, &mut out, i); continue; }
        if b == b'`' { in_tpl = true; i += 1; continue; }
        update_tpl_braces(b, &mut tpl_braces, &mut in_tpl);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Matches a `.innerHTML`, `.outerHTML`, or `.insertAdjacentHTML(?.(` sink after `.`.
/// @outputs: 2
fn match_dot_sink(bytes: &[u8], i: usize) -> Option<(String, usize)> {
    let n = bytes.len();
    let mut j = i + 1;
    while j < n && bytes[j].is_ascii_whitespace() { j += 1; }
    for prop in ["innerHTML", "outerHTML"] {
        let end = j + prop.len();
        let ok = bytes[j..].starts_with(prop.as_bytes()) && (end >= n || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_'));
        if ok { return Some((format!(".{prop}"), end)); }
    }
    if !bytes[j..].starts_with(b"insertAdjacentHTML") { return None; }
    let mut k = j + 18;
    while k < n && bytes[k].is_ascii_whitespace() { k += 1; }
    let opt = bytes[k..].starts_with(b"?.");
    if opt { k += 2; while k < n && bytes[k].is_ascii_whitespace() { k += 1; } }
    if k >= n || bytes[k] != b'(' { return None; }
    Some((if opt { ".insertAdjacentHTML?.(" } else { ".insertAdjacentHTML(" }.to_string(), k + 1))
}

/// Matches `document.write(`, `document?.write(`, `document.writeln(`, or `document?.writeln(`.
/// @outputs: 2
fn match_doc_write_sink(bytes: &[u8], i: usize) -> Option<(String, usize)> {
    let n = bytes.len();
    let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
    if !prev_ok || !bytes[i..].starts_with(b"document") { return None; }
    let mut j = i + 8;
    while j < n && bytes[j].is_ascii_whitespace() { j += 1; }
    let opt = bytes[j..].starts_with(b"?.");
    if opt { j += 2; } else if bytes.get(j) == Some(&b'.') { j += 1; } else { return None; }
    while j < n && bytes[j].is_ascii_whitespace() { j += 1; }
    let is_ln = bytes[j..].starts_with(b"writeln");
    if !is_ln && !bytes[j..].starts_with(b"write") { return None; }
    j += if is_ln { 7 } else { 5 };
    while j < n && bytes[j].is_ascii_whitespace() { j += 1; }
    if bytes.get(j) != Some(&b'(') { return None; }
    let sep = if opt { "?." } else { "." };
    let fn_nm = if is_ln { "writeln(" } else { "write(" };
    Some((format!("document{sep}{fn_nm}"), j + 1))
}

/// Matches a JS DOM XSS sink starting at `bytes[i]`: `.innerHTML`, `.outerHTML`, `document.write(ln)(`, `.insertAdjacentHTML(?.(`.
/// @outputs: 2
fn match_sink_at(bytes: &[u8], i: usize) -> Option<(String, usize)> {
    if bytes[i] == b'.' { return match_dot_sink(bytes, i); }
    if bytes[i] == b'd' { return match_doc_write_sink(bytes, i); }
    None
}

/// Scans JavaScript text and returns 1-based `(line, sink_token)` hits for DOM XSS sinks.
/// @outputs: 1
pub fn find_dom_xss_sinks(js: &str) -> Vec<(usize, String)> {
    let cleaned = strip_js_comments_and_quotes(js);
    let bytes = cleaned.as_bytes();
    let mut hits = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < bytes.len() && hits.len() < MAX_HITS {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if let Some((tok, next_i)) = match_sink_at(bytes, i) {
            hits.push((line, tok));
            i = next_i;
            continue;
        }
        i += 1;
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @outputs: 1
    #[test]
    fn test_regex_after_else_and_postfix_division() {
        let safe = "if (ok) return true; else /\x22/.test(s); const m = 'el.innerHTML = x';";
        assert!(find_dom_xss_sinks(safe).is_empty());

        let vuln = "const a = x++ / 2; el.innerHTML = p; const b = 1 / 2;";
        let hits = find_dom_xss_sinks(vuln);
        assert_eq!(hits, vec![(1, ".innerHTML".to_string())]);
    }

    /// @outputs: 1
    #[test]
    fn test_template_expr_and_optional_chaining() {
        let prose = "const t = `never use el.innerHTML = x`;";
        assert!(find_dom_xss_sinks(prose).is_empty());

        let expr = "const out = `${document.write(loc)}`;\nel.insertAdjacentHTML?.('beforeend', h);";
        let hits = find_dom_xss_sinks(expr);
        assert_eq!(hits, vec![(1, "document.write(".to_string()), (2, ".insertAdjacentHTML?.(".to_string())]);
    }

    /// @outputs: 1
    #[test]
    fn test_redteam_s3_if_regex_and_optional_doc_write() {
        let js = "if (ok) /\"/.test(s);\nel.innerHTML = userInput;\nconst z = \"x\";\ndocument?.write(userInput);";
        let hits = find_dom_xss_sinks(js);
        assert_eq!(hits, vec![(2, ".innerHTML".to_string()), (4, "document?.write(".to_string())]);
    }

    /// @outputs: 1
    #[test]
    fn test_round2_s6_default_regex_and_prop_division() {
        let js1 = "export default /'/.test(s);\nel.innerHTML = x;";
        assert_eq!(find_dom_xss_sinks(js1), vec![(2, ".innerHTML".to_string())]);

        let js2 = "const x = obj.delete / 2;\nel.innerHTML = x;\nconst y = 1 / 2;";
        assert_eq!(find_dom_xss_sinks(js2), vec![(2, ".innerHTML".to_string())]);
    }
}

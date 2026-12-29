//! `scan_field_line_re`: the scanner for Python `FIELD_LINE_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 21. FIELD_LINE_RE
//
// Anchored to ^; 329 matches on the corpus (many originals start with
// "assistant: ..." or "user: ...").

/// Scanner for FIELD_LINE_RE.
///
/// Python pattern: `^\s*[A-Za-z][A-Za-z0-9 _./()-]{0,80}:\s*\S`
///
/// Matches a field label followed by content at the start of the string.
/// 329 matches on the corpus (transcripts beginning with `assistant:`,
/// `user:`, etc.).
///
/// No capturing groups.
pub fn scan_field_line_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    let mut pos = 0;
    // \s*
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    // [A-Za-z]
    if pos >= n || !chars[pos].is_ascii_alphabetic() { return Vec::new(); }
    pos += 1;
    // [A-Za-z0-9 _./()-]{0,80}
    let mut count = 0;
    while pos < n && count < 80 && is_field_label_body(chars[pos]) {
        pos += 1;
        count += 1;
    }
    // :
    if pos >= n || chars[pos] != ':' { return Vec::new(); }
    pos += 1;
    // \s*
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    // \S
    if pos >= n || is_python_whitespace(chars[pos]) { return Vec::new(); }
    pos += 1;
    vec![ScannerMatch::new(0, pos, &chars)]
}

/// True if `c` is in `[A-Za-z0-9 _./()-]` (FIELD_LINE_RE label body class).
#[inline]
fn is_field_label_body(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || c == ' '
        || c == '_'
        || c == '.'
        || c == '/'
        || c == '('
        || c == ')'
        || c == '-'
}

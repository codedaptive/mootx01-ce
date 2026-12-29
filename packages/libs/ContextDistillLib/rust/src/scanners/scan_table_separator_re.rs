//! `scan_table_separator_re`: the scanner for Python `TABLE_SEPARATOR_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 22. TABLE_SEPARATOR_RE  — 0 matches on corpus
//
// Python:
//   TABLE_SEPARATOR_RE = re.compile(
//       r"^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$"
//   )

/// Scanner for TABLE_SEPARATOR_RE.
///
/// Python pattern: `^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$`
///
/// Matches a Markdown table separator row like `|---|---|`.
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_table_separator_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    let mut pos = 0;
    // \s*
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    // \|?
    if pos < n && chars[pos] == '|' { pos += 1; }
    // Helper: match :?-{3,}:?\s*
    let try_cell = |mut p: usize| -> Option<usize> {
        if p < n && chars[p] == ':' { p += 1; }
        let dash_start = p;
        while p < n && chars[p] == '-' { p += 1; }
        if p - dash_start < 3 { return None; }
        if p < n && chars[p] == ':' { p += 1; }
        while p < n && is_python_whitespace(chars[p]) { p += 1; }
        Some(p)
    };
    // First cell
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    pos = match try_cell(pos) { Some(p) => p, None => return Vec::new() };
    // (?:\|\s*:?-{3,}:?\s*)+ — at least one more. A pipe whose cell does not
    // match is not consumed: the group ends before it, and the `\|?` below takes it.
    let mut count = 0;
    while pos < n && chars[pos] == '|' {
        let pipe_at = pos;
        let mut cell = pos + 1;
        while cell < n && is_python_whitespace(chars[cell]) { cell += 1; }
        match try_cell(cell) {
            Some(p) => { pos = p; count += 1; }
            None => { pos = pipe_at; break; }
        }
    }
    if count < 1 { return Vec::new(); }
    // \|?
    if pos < n && chars[pos] == '|' { pos += 1; }
    // \s*$
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    if pos != n { return Vec::new(); }
    vec![ScannerMatch::new(0, n, &chars)]
}

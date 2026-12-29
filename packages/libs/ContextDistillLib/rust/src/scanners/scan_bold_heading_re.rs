//! `scan_bold_heading_re`: the scanner for Python `BOLD_HEADING_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 20. BOLD_HEADING_RE  — 0 matches on corpus
// Python: re.compile(r"^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$")

/// Scanner for BOLD_HEADING_RE.
///
/// Python pattern: `^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$`
///
/// Matches a bold Markdown heading occupying an entire line.
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_bold_heading_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    let mut pos = 0;
    // \s*
    while pos < n && is_python_whitespace(chars[pos]) && chars[pos] != '\n' { pos += 1; }
    // **
    if pos + 1 >= n || chars[pos] != '*' || chars[pos + 1] != '*' { return Vec::new(); }
    pos += 2;
    // [^*\n]{1,120}
    let content_start = pos;
    let mut count = 0;
    while pos < n && chars[pos] != '*' && chars[pos] != '\n' && count < 120 {
        pos += 1; count += 1;
    }
    if count < 1 { return Vec::new(); }
    // **
    if pos + 1 >= n || chars[pos] != '*' || chars[pos + 1] != '*' { return Vec::new(); }
    pos += 2;
    // \s*
    while pos < n && is_python_whitespace(chars[pos]) && chars[pos] != '\n' { pos += 1; }
    // :?
    if pos < n && chars[pos] == ':' { pos += 1; }
    // [ \t]*
    while pos < n && (chars[pos] == ' ' || chars[pos] == '\t') { pos += 1; }
    // $ — end of string (no newline within content)
    if pos != n { return Vec::new(); }
    // Verify no \n in content
    if chars[content_start..pos].iter().any(|&c| c == '\n') { return Vec::new(); }
    vec![ScannerMatch::new(0, n, &chars)]
}

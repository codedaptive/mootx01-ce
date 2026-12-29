//! `scan_markdown_heading_re`: the scanner for Python `MARKDOWN_HEADING_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 19. MARKDOWN_HEADING_RE  — 0 matches on corpus
//
// Python: re.compile(r"^(?P<marks>#{1,6})\s+\S")
// Groups: [full_match, marks]

/// Scanner for MARKDOWN_HEADING_RE.
///
/// Python pattern: `^(?P<marks>#{1,6})\s+\S`
///
/// Matches a Markdown heading line starting with 1-6 `#` chars followed
/// by whitespace and at least one non-whitespace char.  Anchored to
/// start of string.  0 matches on the 509-row corpus.
///
/// `groups[0]` = full match; `groups[1]` = `marks` (the `#` chars).
pub fn scan_markdown_heading_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut pos = 0;
    // `^` — must be at position 0
    let mark_start = pos;
    let mut count = 0;
    while pos < chars.len() && chars[pos] == '#' && count < 6 {
        pos += 1;
        count += 1;
    }
    if count == 0 { return Vec::new(); }
    // \s+ (at least one)
    if pos >= chars.len() || !is_python_whitespace(chars[pos]) { return Vec::new(); }
    while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
    // \S (at least one non-whitespace)
    if pos >= chars.len() || is_python_whitespace(chars[pos]) { return Vec::new(); }
    pos += 1; // consume the \S char
    let full_text: String = chars[0..pos].iter().collect();
    let marks_text: String = chars[mark_start..count].iter().collect();
    vec![ScannerMatch {
        start_cp: 0,
        end_cp: pos,
        groups: vec![Some(full_text), Some(marks_text)],
    }]
}

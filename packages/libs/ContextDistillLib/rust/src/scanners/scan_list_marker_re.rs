//! `scan_list_marker_re`: the scanner for Python `LIST_MARKER_RE`.

use crate::python_text::{is_python_whitespace, py_digit};
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 4. LIST_MARKER_RE
//
// Python: re.compile(r"^\s*(?:[-*+•]|\d+[.)])\s+")
//
// `^` without re.MULTILINE → only matches at position 0.
// On the 509-row corpus the originals do not start with list markers,
// so this returns 0 matches.

/// Scanner for LIST_MARKER_RE.
///
/// Python pattern: `^\s*(?:[-*+•]|\d+[.)])\s+`
///
/// Matches a list marker at the start of the string only (no MULTILINE).
/// Returns 0 matches for strings that don't start with list markers.
///
/// No capturing groups.
pub fn scan_list_marker_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    if chars.is_empty() {
        return Vec::new();
    }
    let mut pos = 0;
    // \s*
    while pos < chars.len() && is_python_whitespace(chars[pos]) {
        pos += 1;
    }
    // [-*+•] or \d+[.)]
    let bullet_end = if pos < chars.len()
        && (chars[pos] == '-'
            || chars[pos] == '*'
            || chars[pos] == '+'
            || chars[pos] == '\u{2022}')
    {
        pos + 1
    } else {
        // Python \d is Unicode decimal (Nd), including non-ASCII list numbers.
        let digit_start = pos;
        while pos < chars.len() && py_digit(chars[pos]) {
            pos += 1;
        }
        if pos == digit_start {
            return Vec::new(); // no bullet char or digits
        }
        if pos >= chars.len() || (chars[pos] != '.' && chars[pos] != ')') {
            return Vec::new();
        }
        pos + 1
    };
    // \s+ (at least one)
    let mut trail_end = bullet_end;
    if trail_end >= chars.len() || !is_python_whitespace(chars[trail_end]) {
        return Vec::new();
    }
    while trail_end < chars.len() && is_python_whitespace(chars[trail_end]) {
        trail_end += 1;
    }
    vec![ScannerMatch::new(0, trail_end, &chars)]
}

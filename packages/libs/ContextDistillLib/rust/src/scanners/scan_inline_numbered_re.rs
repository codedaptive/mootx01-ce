//! `scan_inline_numbered_re`: the scanner for Python `INLINE_NUMBERED_RE`.

use crate::python_text::{is_python_whitespace, py_digit};
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 3. INLINE_NUMBERED_RE
//
// Python: re.compile(r"(?:^|\s)(?P<marker>\d+[.)]\s+)")
// Groups: [full_match, marker_group]

/// Scanner for INLINE_NUMBERED_RE.
///
/// Python pattern: `(?:^|\s)(?P<marker>\d+[.)]\s+)`
///
/// Matches a numbered list marker (`1. `, `2) `, etc.) that is preceded
/// by either the start of the string or a whitespace character.  The
/// named group `marker` captures `\d+[.)]\s+` (without the leading
/// whitespace or `^`).
///
/// `groups[0]` = full match (includes leading whitespace or nothing for `^`)
/// `groups[1]` = `marker` group (`\d+[.)]\s+`)
pub fn scan_inline_numbered_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Python `(?:^|\s)` at position i. The `^` branch is zero-width and only
        // matches at position 0, so it is tried first there and needs a digit at 0.
        // Otherwise the `\s` branch consumes the whitespace char at i and the marker
        // digits start at i + 1. At position 0 with leading whitespace (" 1. foo")
        // the `^` branch fails and the `\s` branch matches.
        let (match_start, digit_start) = if i == 0 && py_digit(chars[0]) {
            (0, 0) // ^ with digits starting at 0
        } else if is_python_whitespace(chars[i]) && i + 1 < chars.len() && py_digit(chars[i + 1]) {
            (i, i + 1) // \s at i, digits at i + 1
        } else {
            i += 1;
            continue;
        };

        // Match \d+
        let mut pos = digit_start;
        while pos < chars.len() && py_digit(chars[pos]) {
            pos += 1;
        }
        if pos == digit_start {
            i += 1;
            continue; // no digits
        }
        // Match [.)]
        if pos >= chars.len() || (chars[pos] != '.' && chars[pos] != ')') {
            i += 1;
            continue;
        }
        pos += 1;
        // Match \s+ (at least one whitespace)
        if pos >= chars.len() || !is_python_whitespace(chars[pos]) {
            i += 1;
            continue;
        }
        let marker_start = digit_start;
        while pos < chars.len() && is_python_whitespace(chars[pos]) {
            pos += 1;
        }
        let marker_end = pos;
        let match_end = marker_end;

        results.push(ScannerMatch::with_group(
            match_start,
            match_end,
            &chars,
            marker_start,
            marker_end,
        ));
        i = match_end; // advance past the match (non-overlapping)
    }
    results
}

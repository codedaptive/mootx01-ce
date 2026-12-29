//! `scan_fence_open_re`: the scanner for Python `FENCE_OPEN_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 18. FENCE_OPEN_RE  — 0 matches on corpus
//
// Python: re.compile(r"^\s*(`{3,}|~{3,})")
// Groups: [full_match, fence_chars]

/// Scanner for FENCE_OPEN_RE.
///
/// Python pattern: `` ^\s*(`{3,}|~{3,}) ``
///
/// Matches a code-fence opening line (3+ backticks or tildes, possibly
/// with leading whitespace).  Anchored to start of string.  0 matches
/// on the 509-row corpus.
///
/// `groups[0]` = full match; `groups[1]` = the fence character sequence.
pub fn scan_fence_open_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut pos = 0;
    while pos < chars.len() && is_python_whitespace(chars[pos]) { pos += 1; }
    let fence_char = if pos < chars.len() && (chars[pos] == '`' || chars[pos] == '~') {
        chars[pos]
    } else {
        return Vec::new();
    };
    let fence_start = pos;
    let mut count = 0;
    while pos < chars.len() && chars[pos] == fence_char {
        pos += 1;
        count += 1;
    }
    if count < 3 {
        return Vec::new();
    }
    let full_text: String = chars[0..pos].iter().collect();
    let group_text: String = chars[fence_start..pos].iter().collect();
    vec![ScannerMatch {
        start_cp: 0,
        end_cp: pos,
        groups: vec![Some(full_text), Some(group_text)],
    }]
}

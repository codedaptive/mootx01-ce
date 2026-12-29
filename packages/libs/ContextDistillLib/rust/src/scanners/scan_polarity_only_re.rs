//! `scan_polarity_only_re`: the scanner for Python `POLARITY_ONLY_RE`.

use crate::python_text::{is_python_whitespace, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;

// 24. POLARITY_ONLY_RE  (IGNORECASE)  — 0 matches on corpus
// Python: re.compile(r"^\s*(?:yes|no)\b[.!?\s]*$", re.IGNORECASE)

/// Scanner for POLARITY_ONLY_RE.
///
/// Python pattern: `^\s*(?:yes|no)\b[.!?\s]*$` (IGNORECASE)
///
/// Matches strings that are only "yes" or "no" (with optional punctuation).
/// 0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_polarity_only_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    let mut pos = 0;
    while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
    let word_len = if case_insensitive_match(&chars, pos, "yes") { 3 }
                   else if case_insensitive_match(&chars, pos, "no") { 2 }
                   else { return Vec::new(); };
    let word_end = pos + word_len;
    // \b after "yes"/"no"
    if !word_boundary_at(&chars, word_end) { return Vec::new(); }
    let mut end = word_end;
    while end < n && (chars[end] == '.' || chars[end] == '!' || chars[end] == '?' || is_python_whitespace(chars[end])) {
        end += 1;
    }
    if end != n { return Vec::new(); }
    vec![ScannerMatch::new(0, n, &chars)]
}

//! `scan_pipe_split_re`: the scanner for Python `PIPE_SPLIT_RE`.

use crate::python_text::is_python_whitespace;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 2. PIPE_SPLIT_RE
// Python: re.compile(r"\s+\|\s+")

/// Scanner for PIPE_SPLIT_RE.
///
/// Python pattern: `\s+\|\s+`
///
/// Matches one or more whitespace chars, a pipe `|`, and one or more
/// whitespace chars.  Used as a field separator in enrichment trailer
/// content and in pipe-delimited text.
///
/// No capturing groups: `groups[0]` is the full match.
pub fn scan_pipe_split_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !is_python_whitespace(chars[i]) {
            i += 1;
            continue;
        }
        // Leading \s+
        let start = i;
        while i < chars.len() && is_python_whitespace(chars[i]) {
            i += 1;
        }
        // Literal |
        if i < chars.len() && chars[i] == '|' {
            let pipe_pos = i;
            i += 1;
            // Trailing \s+
            if i < chars.len() && is_python_whitespace(chars[i]) {
                while i < chars.len() && is_python_whitespace(chars[i]) {
                    i += 1;
                }
                results.push(ScannerMatch::new(start, i, &chars));
            } else {
                // No trailing whitespace — not a match; restart after pipe
                i = pipe_pos + 1;
            }
        }
        // If no |, continue from after leading whitespace (i already advanced)
    }
    results
}

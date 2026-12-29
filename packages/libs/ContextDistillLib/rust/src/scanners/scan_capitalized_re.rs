//! `scan_capitalized_re`: the scanner for Python `CAPITALIZED_RE`.

use crate::python_text::py_word_char;
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

/// True if `c` is in `[A-Za-z0-9_-]` (CAPITALIZED_RE body class).
#[inline]
fn is_cap_body(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

// 8. CAPITALIZED_RE
// Python: re.compile(r"\b[A-Z][A-Za-z0-9_-]+\b")

/// Scanner for CAPITALIZED_RE.
///
/// Python pattern: `\b[A-Z][A-Za-z0-9_-]+\b`
///
/// Matches words starting with an uppercase ASCII letter followed by
/// at least one additional `[A-Za-z0-9_-]` character, bounded by `\b`.
///
/// Backtracking: `[A-Za-z0-9_-]+` is greedy.  If the trailing `\b`
/// fails (e.g. the match ends on a `-` which is not a `\w` char),
/// the scanner backtracks by trimming trailing hyphens until `\b`
/// holds or no body chars remain.
///
/// No capturing groups.
pub fn scan_capitalized_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Leading \b: left must be non-word-char (or start of string),
        // and the char at i must be an uppercase ASCII letter (word char).
        let left_non_word = i == 0 || !py_word_char(chars[i - 1]);
        if !left_non_word || !chars[i].is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let start = i;
        i += 1; // consume [A-Z]
        let body_start = i;
        // Greedy: consume [A-Za-z0-9_-]+
        while i < chars.len() && is_cap_body(chars[i]) {
            i += 1;
        }
        if i == body_start {
            // No body chars: `\b[A-Z]\b` — the + requires at least one.
            continue;
        }
        // Backtrack trailing hyphens: `-` is not a \w char, so the right
        // \b would require the char after `-` to be a word char, which is
        // uncommon.  Trim trailing `-` to find the natural word end.
        let mut end = i;
        while end > body_start && chars[end - 1] == '-' {
            end -= 1;
        }
        if end == body_start {
            // All body chars were hyphens — no match.
            continue;
        }
        // Check trailing \b: char before end must be word char (guaranteed
        // since we stripped trailing `-`), char at end must be non-word.
        let right_non_word = end == chars.len() || !py_word_char(chars[end]);
        if right_non_word {
            results.push(ScannerMatch::new(start, end, &chars));
            i = end; // resume after trimmed end
        }
        // If right boundary fails even after trimming, skip (i already past start).
    }
    results
}

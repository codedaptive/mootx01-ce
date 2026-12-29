//! `scan_date_re`: the scanner for Python `DATE_RE`.

use crate::python_text::{py_digit, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;
use super::date_digits::try_date_re_at;

// 7. DATE_RE

/// Scanner for DATE_RE.
///
/// Python pattern (combined):
/// `\b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b`
///
/// Three ordered alternatives, all bounded by `\b`:
/// 1. ISO date with optional time: `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS]`
/// 2. Short date: `M/D/YY` or `M-D-YYYY` (1-2 digits, separator, 2-4 year)
/// 3. Four-digit year: `YYYY` (exactly 4 digits at word boundaries)
///
/// No capturing groups.
pub fn scan_date_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Require leading \b (digit is a word char, so left must be non-word)
        if !py_digit(chars[i]) {
            i += 1;
            continue;
        }
        if !word_boundary_at(&chars, i) {
            i += 1;
            continue;
        }
        if let Some(end) = try_date_re_at(&chars, i) {
            results.push(ScannerMatch::new(i, end, &chars));
            i = end;
        } else {
            i += 1;
        }
    }
    results
}

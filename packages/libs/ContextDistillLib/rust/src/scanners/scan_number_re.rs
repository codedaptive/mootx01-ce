//! `scan_number_re`: the scanner for Python `NUMBER_RE`.

use crate::python_text::{py_digit, word_boundary_at};
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 6. NUMBER_RE
// Python: re.compile(r"\b\d+(?:[.,]\d+)?\b")

/// Scanner for NUMBER_RE.
///
/// Python pattern: `\b\d+(?:[.,]\d+)?\b`
///
/// Matches digit sequences at word boundaries, optionally followed by
/// `.` or `,` and more digits (for decimal/thousands notation).
///
/// The `\b` uses Python's Unicode `\w` definition (`py_word_char`).
///
/// No capturing groups.
pub fn scan_number_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let mut results = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !py_digit(chars[i]) {
            i += 1;
            continue;
        }
        // Check leading \b: char before must not be word char (or start)
        if !word_boundary_at(&chars, i) {
            i += 1;
            continue;
        }
        let start = i;
        // Consume \d+
        while i < chars.len() && py_digit(chars[i]) {
            i += 1;
        }
        // Try optional [.,]\d+
        let extended_end = if i < chars.len() && (chars[i] == '.' || chars[i] == ',') {
            if i + 1 < chars.len() && py_digit(chars[i + 1]) {
                let mut j = i + 1;
                while j < chars.len() && py_digit(chars[j]) {
                    j += 1;
                }
                if word_boundary_at(&chars, j) {
                    j
                } else {
                    i // revert: no trailing boundary after decimal
                }
            } else {
                i
            }
        } else {
            i
        };

        let end = extended_end;
        // Check trailing \b at end (if we didn't extend with decimal)
        let end = if end == i {
            if word_boundary_at(&chars, i) { i } else {
                // trailing boundary failed at plain digit end; skip
                continue;
            }
        } else {
            end
        };

        results.push(ScannerMatch::new(start, end, &chars));
        i = end; // advance past the full match (decimal extension may go further than digit run)
    }
    results
}

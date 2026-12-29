//! `scan_date_lead`: whether a line starts with a date.

use crate::python_text::is_python_whitespace;
use super::date_digits::{try_iso_date, try_short_date, word_boundary_after_digit};

/// Return true if `line` starts with optional whitespace then a date.
///
/// Mirrors Python's DATE_LEAD regex used in `record_shape_classifier.py`:
/// `^\s*(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4})\b`
/// Alternation order matches Python (ISO first, short date second).
/// The `\b` word-boundary after the date is checked on both alternatives.
pub(crate) fn scan_date_lead(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;

    // Skip ^\s*
    while i < n && is_python_whitespace(chars[i]) {
        i += 1;
    }

    // Try ISO date first (Python left-to-right alternation)
    if let Some(end) = try_iso_date(&chars, i) {
        if word_boundary_after_digit(&chars, end) {
            return true;
        }
    }

    // Try short date
    if let Some(end) = try_short_date(&chars, i) {
        if word_boundary_after_digit(&chars, end) {
            return true;
        }
    }

    false
}

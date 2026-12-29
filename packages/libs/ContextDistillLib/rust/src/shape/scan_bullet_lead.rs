//! `scan_bullet_lead`: whether a line starts with a bullet or numbered item.

use crate::python_text::{is_python_whitespace, py_digit};

/// Return true if `line` starts with a list bullet or numbered item.
///
/// Mirrors Python's BULLET_LEAD regex:
///   `^\s*(?:[-*+]\s+|\d+[.)]\s+)`
///
/// Note: `\s+` requires at least one whitespace character after the marker.
pub(crate) fn scan_bullet_lead(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;

    // Skip \s*
    while i < n && is_python_whitespace(chars[i]) {
        i += 1;
    }
    if i >= n {
        return false;
    }

    // Alternative 1: [-*+]\s+
    if chars[i] == '-' || chars[i] == '*' || chars[i] == '+' {
        return i + 1 < n && is_python_whitespace(chars[i + 1]);
    }

    // Alternative 2: \d+[.)]\s+
    if py_digit(chars[i]) {
        let mut j = i;
        while j < n && py_digit(chars[j]) {
            j += 1;
        }
        if j > i && j < n && (chars[j] == '.' || chars[j] == ')') {
            return j + 1 < n && is_python_whitespace(chars[j + 1]);
        }
    }

    false
}

//! Token-shape tests behind the abbreviation check.

use crate::python_text::is_python_whitespace;

/// Return true if `line_prefix` matches `^\s*(?:[A-Za-z][A-Za-z ]{0,24}:\s*)?\d+\.$` (hand-written fullmatch).
pub(super) fn is_numbered_item_prefix(chars: &[char]) -> bool {
    let n = chars.len();
    let mut i = 0;
    // Skip \s*
    while i < n && is_python_whitespace(chars[i]) { i += 1; }
    // Optional `[A-Za-z][A-Za-z ]{0,24}:\s*` (speaker label)
    if i < n && chars[i].is_ascii_alphabetic() {
        let label_start = i;
        i += 1;
        while i < n && (i - label_start) <= 24 {
            if chars[i].is_ascii_alphabetic() || chars[i] == ' ' {
                i += 1;
            } else {
                break;
            }
        }
        if i < n && chars[i] == ':' {
            i += 1;
            while i < n && is_python_whitespace(chars[i]) { i += 1; }
            // Now expect \d+\.
        } else {
            // Not a label — reset.
            i = 0;
            while i < n && is_python_whitespace(chars[i]) { i += 1; }
        }
    }
    // \d+
    let digit_start = i;
    while i < n && chars[i].is_ascii_digit() { i += 1; }
    if i == digit_start { return false; }
    // \.  (the period is at index, so chars[n-1] == '.')
    i < n && chars[i] == '.' && i == n - 1
}

/// Return true if `prefix` ends with two or more `\b[A-Za-z]\.` sequences.
///
/// Mirrors `re.search(r"(?:\b[A-Za-z]\.){2,}$", prefix)`.
pub(super) fn has_repeated_single_letter_abbrev(chars: &[char]) -> bool {
    // Walk backwards from end looking for letter-dot pairs.
    let n = chars.len();
    if n < 4 { return false; } // need at least two "X."
    let mut count = 0;
    let mut i = n;
    // From the end, we expect alternating '.' and letter, with optional boundary.
    while i >= 2 {
        // Check chars[i-2] is alpha, chars[i-1] is '.'
        let c_letter = chars[i - 2];
        let c_dot = chars[i - 1];
        if c_dot == '.' && c_letter.is_ascii_alphabetic() {
            // Check word boundary before the letter.
            let before = if i >= 3 { chars[i - 3] } else { '\0' };
            let is_boundary = i < 3 || !before.is_ascii_alphanumeric();
            if is_boundary {
                count += 1;
                i -= 2;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    count >= 2
}

/// Extract the last `[A-Za-z]+(\.[A-Za-z]+)*` token before a final `.` in `prefix`.
///
/// Mirrors `re.search(r"([A-Za-z]+(?:\.[A-Za-z]+)*)\.$", prefix)`.
pub(super) fn last_alpha_token_before_period(chars: &[char]) -> Option<String> {
    let n = chars.len();
    if n < 2 { return None; }
    // Must end with '.'.
    if chars[n - 1] != '.' { return None; }
    // Walk backward from n-2 collecting [A-Za-z] and '.' separators.
    let mut i = n - 1; // pointing at the final '.'
    // We need at least one letter immediately before this dot.
    if i == 0 || !chars[i - 1].is_ascii_alphabetic() { return None; }
    // Collect token chars backward.
    let mut token_chars: Vec<char> = Vec::new();
    while i > 0 {
        let c = chars[i - 1];
        if c.is_ascii_alphabetic() {
            token_chars.push(c);
            i -= 1;
        } else if c == '.' && !token_chars.is_empty() {
            // Allow internal dots (e.g. "e.g").
            token_chars.push('.');
            i -= 1;
        } else {
            break;
        }
    }
    if token_chars.is_empty() { return None; }
    token_chars.reverse();
    Some(token_chars.into_iter().collect())
}

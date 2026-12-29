//! ASCII case-insensitive literal match shared by the phrase scanners.

use crate::python_text::py_ignorecase_eq;

/// Case-insensitive comparison of chars[pos..] to `s`.
pub(super) fn case_insensitive_match(chars: &[char], pos: usize, s: &str) -> bool {
    let s_chars: Vec<char> = s.chars().collect();
    if pos + s_chars.len() > chars.len() {
        return false;
    }
    for (i, &sc) in s_chars.iter().enumerate() {
        if !py_ignorecase_eq(chars[pos + i], sc) {
            return false;
        }
    }
    true
}

//! The cue-before-value context test shared by the entity and locative checks.

use crate::python_text::{is_python_whitespace, py_ignorecase_eq, py_word_char};

/// Check for `\bcue\s+(?:the\s+)?value\b` (case-insensitive).
///
/// Mirrors Python:
/// ```python
/// re.search(rf"\b{ENTITY_CUE}\s+(?:the\s+)?{re.escape(value)}\b",
///           source, re.IGNORECASE)
/// ```
pub(super) fn has_cue_before_value(source_chars: &[char], cue: &str, value: &str, optional_the: bool) -> bool {
    let cue_chars: Vec<char> = cue.chars().collect();
    let value_chars: Vec<char> = value.chars().collect();
    let n = source_chars.len();
    let cn = cue_chars.len();
    let vn = value_chars.len();

    for i in 0..n {
        // \b before cue: char before must be non-word (or BOF).
        if i > 0 && py_word_char(source_chars[i - 1]) { continue; }
        if i + cn > n { continue; }
        // Match cue.
        let mut c_match = true;
        for k in 0..cn {
            if !py_ignorecase_eq(source_chars[i + k], cue_chars[k]) { c_match = false; break; }
        }
        if !c_match { continue; }
        let after_cue = i + cn;
        // \b after cue (word boundary after the cue word).
        if after_cue < n && py_word_char(source_chars[after_cue]) { continue; }
        let mut j = after_cue;
        // \s+
        if j >= n || !is_python_whitespace(source_chars[j]) { continue; }
        while j < n && is_python_whitespace(source_chars[j]) { j += 1; }
        // (?:the\s+)?  — case-insensitive "the" followed by whitespace.
        if optional_the && j + 3 <= n {
            let the_chars = ['t', 'h', 'e'];
            let is_the = (0..3).all(|k| py_ignorecase_eq(source_chars[j + k], the_chars[k]));
            // "the" must be followed by whitespace (or end of string that still
            // leaves room for value).
            if is_the && (j + 3 >= n || is_python_whitespace(source_chars[j + 3])) {
                // Consume "the" + following whitespace.
                j += 3;
                while j < n && is_python_whitespace(source_chars[j]) { j += 1; }
            }
        }
        // Match value.
        if j + vn > n { continue; }
        let mut v_match = true;
        for k in 0..vn {
            if !py_ignorecase_eq(source_chars[j + k], value_chars[k]) { v_match = false; break; }
        }
        if !v_match { continue; }
        let end = j + vn;
        // \b after value.
        if end < n && py_word_char(source_chars[end]) { continue; }
        return true;
    }
    false
}

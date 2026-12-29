//! Place and country context validation of a trailer value.

use crate::python_text::{is_python_whitespace, py_ignorecase_eq, py_word_char};
use super::has_cue_before_value::has_cue_before_value;

/// LOCATIVE_CUE words (mirrors Python `LOCATIVE_CUE` regex group).
const LOCATIVE_CUE_WORDS: &[&str] = &[
    "in", "at", "from", "to", "near", "around", "inside", "outside",
    "visited", "visiting", "located", "based", "lives", "lived", "moved",
    "travelled", "traveled", "traveling",
];

/// Check for `\blabel\s*(?:is|:)?\s*value\b` (case-insensitive).
///
/// Mirrors Python:
/// ```python
/// re.search(rf"\b{label}\s*(?:is|:)?\s*{re.escape(value)}\b",
///           source, re.IGNORECASE)
/// ```
fn has_explicit_label(source_chars: &[char], label: &str, value: &str) -> bool {
    let label_chars: Vec<char> = label.chars().collect();
    let value_chars: Vec<char> = value.chars().collect();
    let n = source_chars.len();
    let ln = label_chars.len();
    let vn = value_chars.len();

    for i in 0..n {
        if i > 0 && py_word_char(source_chars[i - 1]) { continue; }
        if i + ln > n { continue; }
        let mut l_match = true;
        for k in 0..ln {
            if !py_ignorecase_eq(source_chars[i + k], label_chars[k]) { l_match = false; break; }
        }
        if !l_match { continue; }
        let mut j = i + ln;
        // \s*
        while j < n && is_python_whitespace(source_chars[j]) { j += 1; }
        // (?:is|:)?
        if j < n {
            if j + 2 <= n
                && py_ignorecase_eq(source_chars[j], 'i')
                && py_ignorecase_eq(source_chars[j + 1], 's')
            {
                j += 2;
            } else if source_chars[j] == ':' {
                j += 1;
            }
        }
        // \s*
        while j < n && is_python_whitespace(source_chars[j]) { j += 1; }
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

/// Validate place / country context.
///
/// Returns `Some(reason)` when rejected, `None` when accepted.
///
/// Mirrors Python's place/country-validation block inside `project_intent_trailer`.
pub(super) fn check_locative_context(
    source_chars: &[char],
    value: &str,
    label: &str,
) -> Option<&'static str> {
    let cue = LOCATIVE_CUE_WORDS
        .iter()
        .any(|&cw| has_cue_before_value(source_chars, cw, value, true));

    let explicit = has_explicit_label(source_chars, label, value);

    if !cue && !explicit {
        Some("unsafe-locative-context")
    } else {
        None
    }
}

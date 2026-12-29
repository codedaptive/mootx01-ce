//! Entity-context validation of a trailer value, and the word lists it reads.

use crate::python_text::{
    is_python_whitespace, py_casefold, py_ignorecase_eq, py_strip, py_word_char,
};
use crate::selection::sentence_initial;
use crate::terms::normalized_terms;
use super::has_cue_before_value::has_cue_before_value;

/// Values that are never valid entity names.
/// Mirrors Python `ENTITY_NON_NAME_VALUES`.
const ENTITY_NON_NAME_VALUES: &[&str] = &[
    "absolutely", "acknowledged", "certainly", "correct", "exactly",
    "got it", "great", "hello", "no", "noted", "okay", "perfect",
    "received", "right", "sounds good", "sure", "thanks",
    "thank you", "understood", "yes", "you're welcome", "you are welcome",
];

/// First-term prefixes that disqualify an entity value.
/// Mirrors Python `ENTITY_NON_NAME_PREFIXES`.
const ENTITY_NON_NAME_PREFIXES: &[&str] = &[
    "analyze", "answer", "check", "compare", "convert", "describe",
    "determine", "explain", "extract", "find", "identify", "list",
    "please", "provide", "review", "show", "summarize", "tell", "verify",
    "write",
];

/// ENTITY_CUE words (mirrors Python `ENTITY_CUE` regex group).
const ENTITY_CUE_WORDS: &[&str] = &[
    "called", "named", "project", "company", "person", "store", "city",
    "brand", "organization",
];

/// ENTITY_SUBJECT_CUE words (mirrors Python `ENTITY_SUBJECT_CUE` regex group).
const ENTITY_SUBJECT_CUE_WORDS: &[&str] = &[
    "agreed", "approved", "asked", "attended", "bought", "chose",
    "decided", "discovered", "joined", "lives", "moved", "ordered",
    "owns", "planned", "prefers", "said", "shipped", "works",
];

/// Check for `\bvalue\s+cue\b` (case-insensitive).
///
/// Mirrors Python:
/// ```python
/// re.search(rf"\b{re.escape(value)}\s+{ENTITY_SUBJECT_CUE}\b",
///           source, re.IGNORECASE)
/// ```
fn has_value_before_cue(source_chars: &[char], value: &str, cue: &str) -> bool {
    let value_chars: Vec<char> = value.chars().collect();
    let cue_chars: Vec<char> = cue.chars().collect();
    let n = source_chars.len();
    let vn = value_chars.len();
    let cn = cue_chars.len();

    for i in 0..n {
        if i > 0 && py_word_char(source_chars[i - 1]) { continue; }
        if i + vn > n { continue; }
        let mut v_match = true;
        for k in 0..vn {
            if !py_ignorecase_eq(source_chars[i + k], value_chars[k]) { v_match = false; break; }
        }
        if !v_match { continue; }
        let after_value = i + vn;
        if after_value < n && py_word_char(source_chars[after_value]) { continue; }
        let mut j = after_value;
        // \s+
        if j >= n || !is_python_whitespace(source_chars[j]) { continue; }
        while j < n && is_python_whitespace(source_chars[j]) { j += 1; }
        // Match cue.
        if j + cn > n { continue; }
        let mut c_match = true;
        for k in 0..cn {
            if !py_ignorecase_eq(source_chars[j + k], cue_chars[k]) { c_match = false; break; }
        }
        if !c_match { continue; }
        let end = j + cn;
        // \b after cue.
        if end < n && py_word_char(source_chars[end]) { continue; }
        return true;
    }
    false
}

/// Validate entity context per Python's rules.
///
/// Returns `Some(reason)` when the entity is rejected, `None` when accepted.
///
/// Mirrors Python's entity-validation block inside `project_intent_trailer`.
pub(super) fn check_entity_context(
    source_chars: &[char],
    value: &str,
    occurrences: &[(usize, usize)],
) -> Option<&'static str> {
    let value_chars: Vec<char> = value.chars().collect();
    let value_folded: String = py_casefold(py_strip(&value_chars)).iter().collect();
    if ENTITY_NON_NAME_VALUES.contains(&value_folded.as_str()) {
        return Some("unsafe-entity-context");
    }

    let value_terms = normalized_terms(value);
    if let Some(first_term) = value_terms.first() {
        if ENTITY_NON_NAME_PREFIXES.contains(&first_term.as_str()) {
            return Some("unsafe-entity-context");
        }
    }

    // First char of each occurrence in the source (not the value) is tested.
    let capitalized_any = occurrences.iter().any(|&(start, _end)| {
        start < source_chars.len() && source_chars[start].is_uppercase()
    });

    // Both conditions must hold: starts uppercase AND is not sentence-initial.
    let capitalized = occurrences.iter().any(|&(start, _end)| {
        start < source_chars.len()
            && source_chars[start].is_uppercase()
            && !sentence_initial(source_chars, start)
    });

    let cue = ENTITY_CUE_WORDS
        .iter()
        .any(|&cw| has_cue_before_value(source_chars, cw, value, true));

    let subject_cue = capitalized_any
        && ENTITY_SUBJECT_CUE_WORDS
            .iter()
            .any(|&cw| has_value_before_cue(source_chars, value, cw));

    if !capitalized && !cue && !subject_cue {
        Some("unsafe-entity-context")
    } else {
        None
    }
}

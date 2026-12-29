//! Case-insensitive, word-bounded occurrences of a value in the source.

use crate::python_text::{py_ignorecase_eq, py_word_char};

/// Find all case-insensitive word-boundary-delimited occurrences of `value`
/// in `source_chars` (Python `_source_occurrences`: `re.finditer` with
/// `(?<!\w)value(?!\w)` and `re.IGNORECASE`).
///
/// Returns a list of `(start_cp, end_cp)` pairs in code-point space.
/// `\w` is Python's frozen word class (L*, Nd, Nl, No and `_`), as implemented by `py_word_char`.
pub(super) fn source_occurrences(source_chars: &[char], value: &str) -> Vec<(usize, usize)> {
    let value_chars: Vec<char> = value.chars().collect();
    let vn = value_chars.len();
    let n = source_chars.len();
    if vn == 0 || vn > n {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut i = 0usize;
    while i + vn <= n {
        // Negative lookbehind: char before must not be \w.
        if i > 0 && py_word_char(source_chars[i - 1]) {
            i += 1;
            continue;
        }
        // IGNORECASE compares one scalar at a time; full casefold expansions
        // would change both matching semantics and source coordinates.
        let matched = value_chars.iter().enumerate()
            .all(|(k, &value_char)| py_ignorecase_eq(source_chars[i + k], value_char));
        if matched {
            let end = i + vn;
            // Negative lookahead: char after match must not be \w.
            if end < n && py_word_char(source_chars[end]) {
                i += 1;
                continue;
            }
            result.push((i, end));
            i = end; // Advance past match (no overlapping).
        } else {
            i += 1;
        }
    }
    result
}

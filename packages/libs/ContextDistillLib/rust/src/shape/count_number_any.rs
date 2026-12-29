//! Count of NUMBER_ANY matches in record content.

use crate::python_text::{py_digit, py_word_char};
use super::date_digits::word_boundary_after_digit;

/// Count non-overlapping NUMBER_ANY matches in `content`.
///
/// Mirrors Python's `len(NUMBER_ANY.findall(content))` where:
///   `NUMBER_ANY = re.compile(r"\b\d+(?:[.,]\d+)?\b")`
///
/// Python's regex engine backtracks the optional `(?:[.,]\d+)?` when
/// consuming it would leave no valid `\b` at the end of the match. For
/// example, `£183.39m` — `\d+` matches `183`, the optional `.39` is
/// consumed, then `\b` at `m` fails (both `9` and `m` are word chars).
/// Python backtracks and matches just `183` with `\b` at `.`. This
/// function replicates that behaviour by checking the optional-end
/// boundary first and falling back to the no-optional boundary if needed.
pub(super) fn count_number_any(content: &str) -> i64 {
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    let mut count: i64 = 0;
    let mut i = 0;

    while i < n {
        // \b before: left is non-word (or start) AND current is digit
        let left_is_word = i > 0 && py_word_char(chars[i - 1]);
        if !left_is_word && py_digit(chars[i]) {
            // Match \d+ greedily
            let mut end = i + 1;
            while end < n && py_digit(chars[end]) {
                end += 1;
            }
            let end_without_optional = end;

            // Try optional [.,]\d+ — mirrors Python's `(?:[.,]\d+)?`
            let opt_end = if end < n && (chars[end] == ',' || chars[end] == '.') {
                let after_sep = end + 1;
                if after_sep < n && py_digit(chars[after_sep]) {
                    let mut e = after_sep + 1;
                    while e < n && py_digit(chars[e]) {
                        e += 1;
                    }
                    Some(e)
                } else {
                    None
                }
            } else {
                None
            };

            // Check \b with optional part first (longest match, mirrors greedy)
            if let Some(oe) = opt_end {
                if word_boundary_after_digit(&chars, oe) {
                    count += 1;
                    i = oe;
                    continue;
                }
                // Optional part present but \b failed at opt_end —
                // fall through to try without the optional part.
                // This mirrors Python's backtracking of (?:[.,]\d+)?.
            }

            // Try without optional part
            if word_boundary_after_digit(&chars, end_without_optional) {
                count += 1;
                i = end_without_optional;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    count
}

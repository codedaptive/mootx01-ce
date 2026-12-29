//! Count of DATE_ANY matches in record content.

use crate::python_text::{py_digit, py_word_char};
use super::date_digits::{try_iso_date, try_n_digits, try_short_date, word_boundary_after_digit};

/// Count non-overlapping DATE_ANY matches in `content`.
///
/// Mirrors Python's `len(DATE_ANY.findall(content))` where:
///   `DATE_ANY = re.compile(r"\b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}
///       (?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b")`
///
/// Alternation order is preserved (Python left-to-right: ISO first,
/// short date second, bare year third). When an alternative matches
/// but `\b` fails, the next alternative is tried at the same position —
/// mirroring Python regex backtracking through alternation.
pub(super) fn count_date_any(content: &str) -> i64 {
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    let mut count: i64 = 0;
    let mut i = 0;

    while i < n {
        // Require \b at position i: preceding char is non-word (or start)
        // AND current char is a digit (word char).
        let left_is_word = i > 0 && py_word_char(chars[i - 1]);
        if !left_is_word && py_digit(chars[i]) {
            let mut advanced = false;

            // Alt 1: ISO date
            if let Some(end) = try_iso_date(&chars, i) {
                if word_boundary_after_digit(&chars, end) {
                    count += 1;
                    i = end;
                    advanced = true;
                }
            }

            // Alt 2: short date (only if alt 1 didn't produce a match)
            if !advanced {
                if let Some(end) = try_short_date(&chars, i) {
                    if word_boundary_after_digit(&chars, end) {
                        count += 1;
                        i = end;
                        advanced = true;
                    }
                }
            }

            // Alt 3: bare four-digit year \d{4}
            if !advanced {
                if let Some(end) = try_n_digits(&chars, i, 4) {
                    if word_boundary_after_digit(&chars, end) {
                        count += 1;
                        i = end;
                        advanced = true;
                    }
                }
            }

            if !advanced {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    count
}

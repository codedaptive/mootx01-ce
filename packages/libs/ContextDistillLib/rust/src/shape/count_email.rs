//! Count of EMAIL matches in record content.

use crate::python_text::{is_python_whitespace, py_word_char};

/// Count non-overlapping EMAIL matches in `content`.
///
/// Mirrors Python's `len(EMAIL.findall(content))` where:
///   `EMAIL = re.compile(r"\b[^\s@]+@[^\s@]+\.[^\s@]+\b")`
///
/// Implementation strategy: scan for `@` characters, then match
/// outward — backward for the local part, forward for the domain.
///
/// The domain is scanned greedily (all `[^\s@]` chars), then an
/// `effective_end` is located: the rightmost position within the
/// greedy scan where `\b` holds. This mirrors Python's backtracking
/// behaviour on `[^\s@]+\b` — for example, when a domain like
/// `chicagohealthpartners.com` is followed by a sentence period `.`,
/// the greedy scan includes the period, but `\b` fails there (both
/// sides are non-word: `.` and `\n`). Python backtracks to `com`,
/// where `\b` succeeds (word char `m`, non-word char `.`). The
/// `effective_end` captures this without requiring a full backtracker.
///
/// Python's Unicode `\b` uses alphanumeric characters plus underscore;
/// `py_word_char` supplies that definition at both ends of each match.
pub(super) fn count_email(content: &str) -> i64 {
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    let mut count: i64 = 0;
    let mut i = 0;

    while i < n {
        if chars[i] == '@' {
            let at_pos = i;

            // Scan backward: local part [^\s@]+
            // Must have at least one non-whitespace, non-@ char before '@'.
            if at_pos == 0 {
                i += 1;
                continue;
            }
            let mut local_start = at_pos;
            while local_start > 0
                && !is_python_whitespace(chars[local_start - 1])
                && chars[local_start - 1] != '@'
            {
                local_start -= 1;
            }
            if local_start == at_pos {
                // No local part chars found
                i += 1;
                continue;
            }

            // Check \b at local_start:
            // \b requires one side word and the other non-word.
            let prev_is_word = local_start > 0 && py_word_char(chars[local_start - 1]);
            let first_local_is_word = py_word_char(chars[local_start]);
            if prev_is_word == first_local_is_word {
                // No word boundary — not a valid match start
                i += 1;
                continue;
            }

            // Scan forward: domain [^\s@]+  (greedy)
            let domain_start = at_pos + 1;
            if domain_start >= n {
                i += 1;
                continue;
            }
            let mut domain_end = domain_start;
            while domain_end < n
                && !is_python_whitespace(chars[domain_end])
                && chars[domain_end] != '@'
            {
                domain_end += 1;
            }
            if domain_end == domain_start {
                i += 1;
                continue;
            }

            // effective_end: rightmost position p in (domain_start..=domain_end)
            // where \b holds, i.e. chars[p-1] and chars[p] differ in word status.
            // Scanning from right to left mirrors Python's greedy backtrack.
            // End-of-string (p == n) is treated as non-word, matching regex semantics.
            let effective_end = (domain_start + 1..=domain_end).rev().find(|&p| {
                let prev_is_word = py_word_char(chars[p - 1]);
                let next_is_word = p < n && py_word_char(chars[p]);
                prev_is_word != next_is_word
            });
            let effective_end = match effective_end {
                Some(e) => e,
                None => {
                    i += 1;
                    continue;
                }
            };

            // Find last '.' in [domain_start, effective_end) — mirrors Python's
            // greedy backtrack for [^\s@]+\.  which finds the split at the
            // rightmost dot where both sides of the domain are non-empty.
            let last_dot = (domain_start..effective_end).rev().find(|&j| chars[j] == '.');
            let last_dot = match last_dot {
                Some(d) => d,
                None => {
                    i += 1;
                    continue;
                }
            };

            // Need non-empty text before the dot (within effective domain)
            // and non-empty text after the dot (before effective_end).
            if last_dot == domain_start || last_dot + 1 == effective_end {
                i += 1;
                continue;
            }

            // Valid email match found. Advance past effective_end.
            count += 1;
            i = effective_end;
        } else {
            i += 1;
        }
    }
    count
}

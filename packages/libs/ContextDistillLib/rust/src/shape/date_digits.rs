//! Digit-run and date matchers shared by the date-lead and date-count scanners.

use crate::python_text::{py_digit, py_word_char};

/// After a pattern whose last matched character is at `chars[pos - 1]`
/// (always a digit in our patterns), return true if `\b` holds at `pos`.
///
/// Since the preceding character is a digit (word char), `\b` holds iff
/// the next character (at `pos`) is non-word or we are at end of string.
#[inline]
pub(super) fn word_boundary_after_digit(chars: &[char], pos: usize) -> bool {
    pos >= chars.len() || !py_word_char(chars[pos])
}

/// Match exactly `n` Unicode decimal digits starting at `chars[i]`.
/// Returns `Some(i + n)` if all `n` chars are digits, else `None`.
pub(super) fn try_n_digits(chars: &[char], i: usize, n: usize) -> Option<usize> {
    if i + n > chars.len() {
        return None;
    }
    for j in 0..n {
        if !py_digit(chars[i + j]) {
            return None;
        }
    }
    Some(i + n)
}

/// Match `min..=max` Unicode decimal digits starting at `chars[i]` greedily.
/// Returns `Some(end)` if at least `min` digits matched, else `None`.
fn try_digits_range(chars: &[char], i: usize, min: usize, max: usize) -> Option<usize> {
    let mut count = 0;
    while i + count < chars.len() && py_digit(chars[i + count]) && count < max {
        count += 1;
    }
    if count >= min {
        Some(i + count)
    } else {
        None
    }
}

/// Try to match an ISO date (with optional time suffix) starting at `chars[i]`.
///
/// Mirrors the first alternative of Python's DATE_LEAD and DATE_ANY patterns:
///   `\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?`
///
/// Returns `Some(end_pos)` if the date matched. The optional T-time suffix
/// is consumed when present.
pub(super) fn try_iso_date(chars: &[char], i: usize) -> Option<usize> {
    let mut pos = i;
    // \d{4}
    pos = try_n_digits(chars, pos, 4)?;
    // '-'
    if pos >= chars.len() || chars[pos] != '-' {
        return None;
    }
    pos += 1;
    // \d{2}
    pos = try_n_digits(chars, pos, 2)?;
    // '-'
    if pos >= chars.len() || chars[pos] != '-' {
        return None;
    }
    pos += 1;
    // \d{2}
    pos = try_n_digits(chars, pos, 2)?;
    // Optional: T\d{2}:\d{2}(?::\d{2})?
    if pos < chars.len() && chars[pos] == 'T' {
        let next = pos + 1;
        if let Some(h_end) = try_n_digits(chars, next, 2) {
            if h_end < chars.len() && chars[h_end] == ':' {
                if let Some(m_end) = try_n_digits(chars, h_end + 1, 2) {
                    // Hour and minute matched — update pos
                    pos = m_end;
                    // Optional: :\d{2}
                    if pos < chars.len() && chars[pos] == ':' {
                        if let Some(s_end) = try_n_digits(chars, pos + 1, 2) {
                            pos = s_end;
                        }
                    }
                }
            }
        }
        // If T is followed by malformed time, fall through with pos still at
        // the date-only end (Python regex would not consume the malformed T).
    }
    Some(pos)
}

/// Try to match a short date starting at `chars[i]`.
///
/// Mirrors the second alternative of Python's DATE_LEAD and DATE_ANY:
///   `\d{1,2}[/-]\d{1,2}[/-]\d{2,4}`
///
/// Returns `Some(end_pos)` if matched.
pub(super) fn try_short_date(chars: &[char], i: usize) -> Option<usize> {
    let mut pos = i;
    // \d{1,2} — greedy
    pos = try_digits_range(chars, pos, 1, 2)?;
    // [/-]
    if pos >= chars.len() || (chars[pos] != '/' && chars[pos] != '-') {
        return None;
    }
    pos += 1;
    // \d{1,2}
    pos = try_digits_range(chars, pos, 1, 2)?;
    // [/-]
    if pos >= chars.len() || (chars[pos] != '/' && chars[pos] != '-') {
        return None;
    }
    pos += 1;
    // \d{2,4}
    pos = try_digits_range(chars, pos, 2, 4)?;
    Some(pos)
}

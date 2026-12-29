//! Digit-run and date matchers behind `scan_date_re`.

use crate::python_text::{py_digit, word_boundary_at};

/// Try to match exactly `n` Python regex decimal digits (Nd) at `chars[i]`.
/// Returns the new position (i + n) on success, or None on failure.
pub(super) fn try_n_digits(chars: &[char], i: usize, n: usize) -> Option<usize> {
    if i + n > chars.len() {
        return None;
    }
    if chars[i..i + n].iter().all(|&c| py_digit(c)) {
        Some(i + n)
    } else {
        None
    }
}

/// Try to match min..=max Python regex decimal digits (Nd).
/// Returns end position if ≥ min digits matched, else None.
fn try_digits_range(chars: &[char], i: usize, min: usize, max: usize) -> Option<usize> {
    let mut count = 0;
    while i + count < chars.len() && py_digit(chars[i + count]) && count < max {
        count += 1;
    }
    if count >= min { Some(i + count) } else { None }
}

/// Try to match an ISO date `\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?`
/// starting at `chars[i]`.  Returns end position on success.
fn try_iso_date(chars: &[char], i: usize) -> Option<usize> {
    let mut pos = try_n_digits(chars, i, 4)?;
    if pos >= chars.len() || chars[pos] != '-' { return None; }
    pos += 1;
    pos = try_n_digits(chars, pos, 2)?;
    if pos >= chars.len() || chars[pos] != '-' { return None; }
    pos += 1;
    pos = try_n_digits(chars, pos, 2)?;
    // Optional T\d{2}:\d{2}(?::\d{2})?
    if pos < chars.len() && chars[pos] == 'T' {
        let t_pos = pos + 1;
        if let Some(h_end) = try_n_digits(chars, t_pos, 2) {
            if h_end < chars.len() && chars[h_end] == ':' {
                if let Some(m_end) = try_n_digits(chars, h_end + 1, 2) {
                    pos = m_end;
                    if pos < chars.len() && chars[pos] == ':' {
                        if let Some(s_end) = try_n_digits(chars, pos + 1, 2) {
                            pos = s_end;
                        }
                    }
                }
            }
        }
        // If T is followed by malformed time, pos stays at the date-only end.
    }
    Some(pos)
}

/// Try short date `\d{1,2}[/-]\d{1,2}[/-]\d{2,4}` starting at `chars[i]`.
fn try_short_date(chars: &[char], i: usize) -> Option<usize> {
    let mut pos = try_digits_range(chars, i, 1, 2)?;
    if pos >= chars.len() || (chars[pos] != '/' && chars[pos] != '-') {
        return None;
    }
    pos += 1;
    pos = try_digits_range(chars, pos, 1, 2)?;
    if pos >= chars.len() || (chars[pos] != '/' && chars[pos] != '-') {
        return None;
    }
    pos += 1;
    try_digits_range(chars, pos, 2, 4)
}

/// Try DATE_RE alternatives in order at position `i` with leading `\b`.
/// Returns end position if any alternative matches.
pub(super) fn try_date_re_at(chars: &[char], i: usize) -> Option<usize> {
    // Alternative 1: ISO date (longest, try first)
    if let Some(end) = try_iso_date(chars, i) {
        if word_boundary_at(chars, end) {
            return Some(end);
        }
    }
    // Alternative 2: short date
    if let Some(end) = try_short_date(chars, i) {
        if word_boundary_at(chars, end) {
            return Some(end);
        }
    }
    // Alternative 3: 4-digit year \d{4}\b
    if let Some(end) = try_n_digits(chars, i, 4) {
        // Must be exactly 4 digits: next char must not be digit
        if word_boundary_at(chars, end) {
            return Some(end);
        }
    }
    None
}

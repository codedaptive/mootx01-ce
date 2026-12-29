//! `scan_embedded_user_fact_re`: the scanner for Python `EMBEDDED_USER_FACT_RE`.

use crate::python_text::{is_python_whitespace, py_digit};
use super::scanner_match::ScannerMatch;
use super::case_insensitive_match::case_insensitive_match;
use super::to_chars::to_chars;
use super::date_digits::try_n_digits;

/// Try ISO datetime to minutes: `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}`.
/// Returns end position if the FULL sequence including T and HH:MM matches.
fn try_iso_datetime_to_minutes(chars: &[char], i: usize) -> Option<usize> {
    let mut pos = try_n_digits(chars, i, 4)?;
    if pos >= chars.len() || chars[pos] != '-' { return None; }
    pos += 1;
    pos = try_n_digits(chars, pos, 2)?;
    if pos >= chars.len() || chars[pos] != '-' { return None; }
    pos += 1;
    pos = try_n_digits(chars, pos, 2)?;
    if pos >= chars.len() || chars[pos] != 'T' { return None; }
    pos += 1;
    pos = try_n_digits(chars, pos, 2)?;
    if pos >= chars.len() || chars[pos] != ':' { return None; }
    pos += 1;
    try_n_digits(chars, pos, 2)
}

/// Check for em-dash U+2014 or ASCII hyphen U+002D.
/// Mirrors `[—-]` in the Python pattern.
#[inline]
fn is_em_or_hyphen(c: char) -> bool {
    c == '\u{2014}' || c == '-'
}

// 17. EMBEDDED_USER_FACT_RE  (IGNORECASE)
// Groups: [full_match, fact_group]

/// Scanner for EMBEDDED_USER_FACT_RE.
///
/// Python pattern: `(?:^|\n).*?(?P<fact>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}[^\n]*?\s[—-]\s*user:\s*[^\n]+)` (IGNORECASE)
///
/// Finds embedded user-fact annotations in diary-style entries.  Each
/// annotation is a line containing an ISO datetime, an em-dash or
/// hyphen after optional context, the literal "user:", and the user's
/// text.
///
/// The `(?:^|\n)` anchor and non-greedy `.*?` mean we find the
/// leftmost ISO datetime on each anchored line.  The `[^\n]*?` in
/// the fact group means we find the earliest `\s[—-]\s*user:` after
/// the datetime.
///
/// `groups[0]` = full match (includes leading `\n` or nothing for `^`)
/// `groups[1]` = `fact` group (ISO datetime through end of line)
pub fn scan_embedded_user_fact_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    let mut results = Vec::new();

    // Collect all anchor positions: 0 (for ^) and each \n position.
    let mut anchors: Vec<usize> = vec![0];
    for (idx, &c) in chars.iter().enumerate() {
        if c == '\n' {
            anchors.push(idx);
        }
    }

    for &anchor in &anchors {
        // Determine where the line body starts (after \n) and ends.
        let line_body_start = if anchor == 0 { 0 } else { anchor + 1 };
        if line_body_start >= n {
            continue;
        }
        let line_end = chars[line_body_start..]
            .iter()
            .position(|&c| c == '\n')
            .map(|p| line_body_start + p)
            .unwrap_or(n);

        if line_body_start >= line_end {
            continue;
        }

        // Non-greedy .*?: try each position on the line for the ISO datetime,
        // starting from the leftmost.
        'dt_search: for dt_offset in 0..(line_end - line_body_start) {
            let dt_pos = line_body_start + dt_offset;
            // Must start with a digit for ISO datetime
            if !py_digit(chars[dt_pos]) {
                continue;
            }
            let Some(dt_end) = try_iso_datetime_to_minutes(&chars, dt_pos) else {
                continue;
            };
            if dt_end > line_end {
                continue;
            }

            // Non-greedy [^\n]*?: find the FIRST \s[—-]\s*user: after dt_end.
            let mut search = dt_end;
            while search < line_end {
                // Look for \s immediately followed by [—-]
                if is_python_whitespace(chars[search]) && search + 1 < line_end && is_em_or_hyphen(chars[search + 1]) {
                    let after_dash = search + 2;
                    // \s* after dash
                    let mut p = after_dash;
                    while p < line_end && is_python_whitespace(chars[p]) {
                        p += 1;
                    }
                    // "user:" case-insensitive (5 chars)
                    if p + 5 <= line_end && case_insensitive_match(&chars, p, "user:") {
                        let after_user_colon = p + 5;
                        // \s* after user:
                        let mut body_start = after_user_colon;
                        while body_start < line_end && is_python_whitespace(chars[body_start]) {
                            body_start += 1;
                        }
                        // [^\n]+ — must have at least one non-newline char
                        if body_start < line_end {
                            // Match found — full match from anchor, fact from dt_pos to line_end
                            let match_start = anchor;
                            let match_end = line_end;
                            results.push(ScannerMatch::with_group(
                                match_start, match_end, &chars,
                                dt_pos, match_end,
                            ));
                            break 'dt_search;
                        }
                    }
                }
                search += 1;
            }
        }
    }
    results
}

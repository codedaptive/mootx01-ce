//! `scan_quantity_value_re`: the scanner for Python `QUANTITY_VALUE_RE`.

use crate::python_text::{is_python_whitespace, py_digit};
use super::scanner_match::ScannerMatch;
use super::to_chars::to_chars;

// 26. QUANTITY_VALUE_RE  — 0 matches on corpus
//
// Python:
//   QUANTITY_VALUE_RE = re.compile(
//       r"^[€£$]?\d+(?:[.,]\d+)?(?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}$"
//   )

/// Scanner for QUANTITY_VALUE_RE.
///
/// Python pattern: `^[€£$]?\d+(?:[.,]\d+)?(?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}$`
///
/// Matches a quantity-value string like "42", "$3.50", "100 USD", "5 kg/m2".
/// Anchored to full string (`^...$`).  0 matches on the 509-row corpus.
///
/// No capturing groups.
pub fn scan_quantity_value_re(text: &str) -> Vec<ScannerMatch> {
    let chars = to_chars(text);
    let n = chars.len();
    if n == 0 { return Vec::new(); }
    let mut pos = 0;
    // [€£$]?
    if chars[pos] == '\u{20AC}' || chars[pos] == '\u{00A3}' || chars[pos] == '$' {
        pos += 1;
    }
    // \d+ (at least one)
    if pos >= n || !py_digit(chars[pos]) { return Vec::new(); }
    while pos < n && py_digit(chars[pos]) { pos += 1; }
    // (?:[.,]\d+)?
    if pos < n && (chars[pos] == ',' || chars[pos] == '.') {
        if pos + 1 < n && py_digit(chars[pos + 1]) {
            pos += 1;
            while pos < n && py_digit(chars[pos]) { pos += 1; }
        }
    }
    // (?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}
    for _ in 0..3 {
        if pos >= n || !is_python_whitespace(chars[pos]) { break; }
        let ws_start = pos;
        while pos < n && is_python_whitespace(chars[pos]) { pos += 1; }
        // [A-Za-z%]
        if pos >= n || (!chars[pos].is_ascii_alphabetic() && chars[pos] != '%') {
            pos = ws_start; // revert
            break;
        }
        pos += 1;
        // [A-Za-z0-9%._/-]*
        while pos < n && is_unit_body(chars[pos]) { pos += 1; }
    }
    // $
    if pos != n { return Vec::new(); }
    vec![ScannerMatch::new(0, n, &chars)]
}

/// True if `c` is in `[A-Za-z0-9%._/-]` (QUANTITY_VALUE_RE unit body).
#[inline]
fn is_unit_body(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '%' || c == '.' || c == '_' || c == '/' || c == '-'
}

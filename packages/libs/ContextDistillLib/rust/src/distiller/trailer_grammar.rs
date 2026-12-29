//! The trailer grammar match and its field split.

use crate::python_text::is_python_whitespace;

/// Match the trailer grammar `\(\*\[\s*(.*?)\s*\]\*\)` against the full
/// `trailer_chars` slice (fullmatch semantics).
///
/// Returns the range of the inner content (between `(*[` and `]*)`) if the
/// entire string matches the grammar.
pub(super) fn match_trailer_grammar(trailer_chars: &[char]) -> Option<std::ops::Range<usize>> {
    let n = trailer_chars.len();
    // Minimum: (*[ ]*)  = 6 chars.
    if n < 6 { return None; }
    // Must start with (*[
    if trailer_chars[0] != '(' || trailer_chars[1] != '*' || trailer_chars[2] != '[' {
        return None;
    }
    // Must end with ]*)
    if trailer_chars[n - 3] != ']' || trailer_chars[n - 2] != '*' || trailer_chars[n - 1] != ')' {
        return None;
    }
    // Inner range: indices 3..(n-3).
    Some(3..(n - 3))
}

/// Split the trailer inner string on commas that precede a field label.
///
/// Mirrors Python:
/// ```python
/// raw_fields = re.split(r",\s*(?=[A-Za-z][A-Za-z0-9_-]*\s*:)", match.group(1))
/// ```
///
/// A comma is a delimiter only when followed (after optional whitespace) by
/// a sequence matching `[A-Za-z][A-Za-z0-9_-]*\s*:` (a field label + colon).
/// A comma inside a numeric value (e.g. `quantity: 1,200`) is data.
pub(super) fn split_trailer_fields(inner: &str) -> Vec<String> {
    let chars: Vec<char> = inner.chars().collect();
    let n = chars.len();
    let mut parts = Vec::new();
    let mut seg_start = 0usize;
    let mut i = 0usize;

    while i < n {
        if chars[i] == ',' {
            // Look ahead for \s*[A-Za-z][A-Za-z0-9_-]*\s*:
            let mut j = i + 1;
            while j < n && is_python_whitespace(chars[j]) { j += 1; }
            if is_field_label_start(&chars, j, n) {
                // Split here.
                parts.push(chars[seg_start..i].iter().collect::<String>());
                seg_start = i + 1;
            }
        }
        i += 1;
    }
    parts.push(chars[seg_start..].iter().collect::<String>());
    parts
}

/// Returns true if `chars[at..]` starts a field label: `[A-Za-z][A-Za-z0-9_-]*\s*:`.
///
/// Mirrors Python lookahead `(?=[A-Za-z][A-Za-z0-9_-]*\s*:)`.
fn is_field_label_start(chars: &[char], at: usize, limit: usize) -> bool {
    if at >= limit { return false; }
    // First char must be ASCII alpha.
    if !chars[at].is_ascii_alphabetic() { return false; }
    let mut i = at + 1;
    // Subsequent chars: [A-Za-z0-9_-]*.
    while i < limit {
        let c = chars[i];
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            i += 1;
        } else {
            break;
        }
    }
    // Optional whitespace then colon.
    while i < limit && is_python_whitespace(chars[i]) { i += 1; }
    i < limit && chars[i] == ':'
}

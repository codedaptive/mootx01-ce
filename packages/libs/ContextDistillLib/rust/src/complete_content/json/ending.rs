//! The line ending kept after compact JSON.

// Keep the line ending after compact JSON as written, whatever its kind;
// joining the JSON to following prose changes the record.
pub(super) fn ending(s: &str) -> &str {
    if s.ends_with("\r\n") {
        return &s[s.len() - 2..];
    }
    match s.chars().next_back() {
        Some(
            c @ ('\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}'
            | '\u{2028}' | '\u{2029}'),
        ) => &s[s.len() - c.len_utf8()..],
        _ => "",
    }
}

//! Python whitespace trim and `splitlines(keepends=True)`, shared by the transforms.

use crate::python_text::is_python_whitespace;

pub(super) fn trim(s: &str) -> &str {
    s.trim_matches(is_python_whitespace)
}

/// Python splitlines(keepends=True), including CRLF and Unicode separators.
pub(super) fn lines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if matches!(
            c,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            let mut end = i + c.len_utf8();
            if c == '\r' && it.peek().map(|(_, c)| *c) == Some('\n') {
                end = it.next().unwrap().0 + 1;
            }
            out.push(&s[start..end]);
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

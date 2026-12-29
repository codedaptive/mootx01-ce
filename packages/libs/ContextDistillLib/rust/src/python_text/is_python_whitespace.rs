//! `is_python_whitespace`: Python `\s` / `str.isspace()` membership.

/// Return true if `c` is a Python whitespace character (`\s`, no `re.ASCII`).
///
/// The set is exactly the oracle's Python 3.15.0 `str.isspace()`, which `\s` and `str.strip()`
/// follow: U+0009-000D, U+001C-U+001F, U+0020, U+0085, U+00A0, U+1680,
/// U+2000-200A, U+2028, U+2029, U+202F, U+205F, U+3000 (29 code points).
///
/// Not `char::is_whitespace()`: that is the Unicode White_Space set, which omits
/// U+001C-U+001F. Python treats those four C0 separators as whitespace, so using
/// `is_whitespace` here would split and trim differently from the oracle.
#[inline]
pub fn is_python_whitespace(c: char) -> bool {
    matches!(
        c as u32,
        0x09..=0x0D
            | 0x1C..=0x1F
            | 0x20
            | 0x85
            | 0xA0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
    )
}

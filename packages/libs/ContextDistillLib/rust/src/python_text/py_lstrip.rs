//! `py_lstrip`: Python `str.lstrip()` over a char slice.

use super::is_python_whitespace::is_python_whitespace;

/// Return the sub-slice with leading whitespace removed.
/// Mirrors Python `str.lstrip()` (no argument → strips whitespace).
pub fn py_lstrip(chars: &[char]) -> &[char] {
    let start = chars.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(chars.len());
    &chars[start..]
}

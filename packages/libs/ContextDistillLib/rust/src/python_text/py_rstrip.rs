//! `py_rstrip`: Python `str.rstrip()` over a char slice.

use super::is_python_whitespace::is_python_whitespace;

/// Return the sub-slice with trailing whitespace removed.
/// Mirrors Python `str.rstrip()` (no argument → strips whitespace).
pub fn py_rstrip(chars: &[char]) -> &[char] {
    let end = chars.iter().rposition(|c| !is_python_whitespace(*c)).map_or(0, |p| p + 1);
    &chars[..end]
}

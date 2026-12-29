//! `py_split`: Python `str.split()` with no argument.

use super::is_python_whitespace::is_python_whitespace;

/// Split on any run of whitespace, discarding leading and trailing
/// whitespace runs, and discarding empty tokens.
///
/// Mirrors Python `text.split()` (no argument):
///   ```python
///   "  hello   world  ".split()  # ['hello', 'world']
///   ```
///
/// Note: Python `str.split()` with no argument splits on any
/// consecutive whitespace and never produces empty strings.
pub fn py_split(chars: &[char]) -> Vec<&[char]> {
    let mut result = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Skip whitespace
        while i < chars.len() && is_python_whitespace(chars[i]) {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        let start = i;
        // Consume non-whitespace token
        while i < chars.len() && !is_python_whitespace(chars[i]) {
            i += 1;
        }
        result.push(&chars[start..i]);
    }
    result
}

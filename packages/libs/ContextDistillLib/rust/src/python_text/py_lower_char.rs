//! `py_lower_char`: Python `str.lower()` of one char.

/// Convert a char to its Python `str.lower()` equivalent.
///
/// May yield several chars, as Python's `str.lower()` does for some code points.
pub fn py_lower_char(c: char) -> Vec<char> {
    c.to_lowercase().collect()
}

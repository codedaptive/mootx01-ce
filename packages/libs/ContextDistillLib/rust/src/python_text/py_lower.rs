//! `py_lower`: Python `str.lower()` of a char slice.

/// Lowercase an entire slice, expanding multi-char lowercases.
/// Mirrors Python `str.lower()`.
pub fn py_lower(chars: &[char]) -> Vec<char> {
    chars.iter().flat_map(|c| c.to_lowercase()).collect()
}

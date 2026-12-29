//! The char vector every scanner works over.

/// Convert `text` to a char vector (code-point array).
pub(super) fn to_chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

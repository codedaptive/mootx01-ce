//! The thousands formatter used by the savings display.

// MARK: - Thousands formatter

/// Format a non-negative `i64` with comma separators every three digits.
///
/// Implemented by hand: no locale dependency, no external crate.
/// The caller is responsible for passing a non-negative value.
/// Examples: 0 -> "0", 800 -> "800", 1200 -> "1,200", 1234567 -> "1,234,567".
pub(super) fn format_thousands(n: i64) -> String {
    let s = n.to_string();
    let len = s.len();
    let mut result = String::with_capacity(len + len.saturating_sub(1) / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result
}

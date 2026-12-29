// context_synthesizer/is_bare_year_or_numeric.rs
//
// The `is_bare_year_or_numeric` function.

/// True when `token` is a bare 4-digit year (1000–2999) or a pure numeric
/// string — neither carries semantic meaning as a pattern.
///
/// Uses `char::is_numeric()` (Unicode numeric category: digits, superscripts,
/// fractions, circled numerals, ...) to match Swift's `Character.isNumber`,
/// which is the Unicode general category "Number". Using `is_ascii_digit()`
/// (0-9 only) would silently pass through Unicode numeric tokens that Swift
/// filters, causing cross-port divergence on non-ASCII input.
pub(super) fn is_bare_year_or_numeric(token: &str) -> bool {
    if !token.chars().all(|c| c.is_numeric()) {
        return false;
    }
    // All-numeric strings of any length are pure numeric — exclude.
    true
}

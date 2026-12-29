//! `quote_string_literal`: text as a SQL string literal.

use super::wrap_doubling::wrap_doubling;

/// `text` as a SQL string literal: wrapped in `'`, every `'` doubled. A `"`
/// is not special inside a string literal and is left as is.
pub fn quote_string_literal(text: &str) -> String {
    wrap_doubling('\'', text)
}

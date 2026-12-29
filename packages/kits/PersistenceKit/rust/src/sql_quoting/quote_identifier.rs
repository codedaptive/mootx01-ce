//! `quote_identifier`: a name as a SQL identifier.

use super::wrap_doubling::wrap_doubling;

/// `name` as a SQL identifier: wrapped in `"`, every `"` doubled. A `'` is
/// not special inside an identifier and is left as is.
pub fn quote_identifier(name: &str) -> String {
    wrap_doubling('"', name)
}

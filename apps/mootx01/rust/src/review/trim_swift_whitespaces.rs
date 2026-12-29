//! `trim_swift_whitespaces`: trims Swift `.whitespaces` from both ends.

use super::is_swift_whitespace::is_swift_whitespace;

/// Trim Swift .whitespaces (is_swift_whitespace; NOT newlines) from both ends.
pub(super) fn trim_swift_whitespaces(s: &str) -> &str {
    s.trim_matches(is_swift_whitespace)
}

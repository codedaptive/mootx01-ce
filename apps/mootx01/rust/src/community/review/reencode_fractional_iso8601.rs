//! `reencode_fractional_iso8601`: a stored review timestamp re-encoded the way
//! Swift writes it, read only with fractional seconds.

use super::reencode_iso8601::reencode_iso8601;

/// As [`reencode_iso8601`], but only text with fractional seconds reads:
/// Swift's resolve parses `generatedAt` with `.withFractionalSeconds` alone.
pub(super) fn reencode_fractional_iso8601(text: &str) -> Option<String> {
    (text.as_bytes().get(19) == Some(&b'.')).then_some(text).and_then(reencode_iso8601)
}

#[cfg(test)] #[path = "reencode_fractional_iso8601_tests.rs"] mod tests;

//! A lens instant argument as epoch milliseconds.

/// A lens instant argument (`splitAt`, `endingAt`, `windowStart`,
/// `windowEnd`) as epoch milliseconds: the ARIA accept set with fractions,
/// offset applied, the parser every caller instant uses.
pub(super) fn parse_iso8601_millis(value: &str) -> Option<i64> {
    super::super::knowledge_journal::rfc3339_millis(value, true)
}

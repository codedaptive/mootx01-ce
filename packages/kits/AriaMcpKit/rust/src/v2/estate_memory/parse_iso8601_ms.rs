/// A filed memory's `event_time`: the decoder's strict RFC 3339 parser, so
/// the instant filed is the instant the caller named (offset applied).
pub(super) fn parse_iso8601_ms(value: &str) -> Option<i64> {
    crate::v2::knowledge_journal::rfc3339_millis(value, true)
}

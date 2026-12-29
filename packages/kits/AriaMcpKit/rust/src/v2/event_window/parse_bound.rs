/// A date-only value (`YYYY-MM-DD`) covers its whole UTC day: the start
/// bound is 00:00:00 and the end bound 23:59:59.999. Anything else must be
/// an ISO-8601 extended-format instant with a zone, with or without
/// fractional seconds; an offset is applied. Spaces and tabs are trimmed.
/// Every spelling outside the accept set at `rfc3339_millis` is refused.
pub fn parse_bound(text: &str, end_of_day: bool) -> Option<i64> {
    let trimmed = text.trim_matches(|c: char| c.is_whitespace()
        && !matches!(c, '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'));
    if trimmed.chars().count() == 10 && !trimmed.contains('T') {
        let suffix = if end_of_day { "T23:59:59.999Z" } else { "T00:00:00Z" };
        return crate::v2::knowledge_journal::rfc3339_millis(&format!("{trimmed}{suffix}"), true);
    }
    crate::v2::knowledge_journal::rfc3339_millis(trimmed, true)
}

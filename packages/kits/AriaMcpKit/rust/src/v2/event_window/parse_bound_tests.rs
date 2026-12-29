// codechi:test zit
use super::parse_bound;

/// An offset bound is the instant it names, and an instant without a
/// zone is refused.
#[test]
fn offset_bounds_are_applied_and_zoneless_instants_refused() {
    assert_eq!(parse_bound("2020-01-01T05:00:00+05:00", false), Some(1_577_836_800_000));
    assert_eq!(parse_bound("2020-01-01T05:00:00+05:00", false), parse_bound("2020-01-01T00:00:00Z", false));
    assert_eq!(parse_bound("2020-01-01T00:00:00", false), None);
    // Compact and hour-only offsets and long fractions are accepted.
    assert_eq!(parse_bound("2020-01-01T05:00:00+0500", false), Some(1_577_836_800_000));
    assert_eq!(parse_bound("2020-01-01T05:00:00+05", false), Some(1_577_836_800_000));
    assert_eq!(parse_bound("2020-01-01T00:00:00.1234567890Z", false), Some(1_577_836_800_123));
    // Fixed-width digit fields: no sign, no overflow on a huge year.
    assert_eq!(parse_bound("+2020-01-01T00:00:00Z", false), None);
    assert_eq!(parse_bound("2020-+1-01T00:00:00Z", false), None);
    assert_eq!(parse_bound("1000000000000000-01-01T00:00:00Z", false), None);
    assert_eq!(crate::v2::knowledge_journal::rfc3339_millis("99999999999999999-01-01T00:00:00Z", true), None);
    // A non-ASCII offset is refused, never split mid-character.
    assert_eq!(parse_bound("2020-01-01T00:00:00+a\u{20AC}", false), None);
    assert_eq!(crate::v2::knowledge_journal::rfc3339_millis("2020-01-01T00:00:00+\u{20AC}0", true), None);
    // Refused here, accepted by Foundation (open ruling): a day the month
    // does not have, and a single-digit field.
    assert_eq!(parse_bound("2020-1-01T00:00:00Z", false), None);
    assert_eq!(parse_bound("2020-02-30", false), None);
}
